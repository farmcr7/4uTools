use crate::{
    adb_server,
    device::*,
    engine::Job,
    store::Result,
    tools::{run, Tool},
};
use serde_json::{json, Value};
use std::net::SocketAddr;

fn prop<'a>(s: &'a str, k: &str) -> Option<&'a str> {
    s.lines()
        .find_map(|l| l.strip_prefix(&format!("[{k}]: ["))?.strip_suffix(']'))
        .filter(|v| !v.is_empty())
}
fn battery(s: &str, k: &str) -> Option<i64> {
    s.lines()
        .find_map(|l| l.trim().strip_prefix(&format!("{k}: "))?.parse().ok())
}
pub fn facts(j: &Job) -> Result<Value> {
    let p = j.text(&["shell", "getprop"])?;
    let optional = |args: &[&str]| j.text(args).unwrap_or_default();
    let b = optional(&["shell", "dumpsys", "battery"]);
    let df = optional(&["shell", "df", "-k", "/sdcard"]);
    let fields: Vec<_> = df
        .lines()
        .last()
        .unwrap_or_default()
        .split_whitespace()
        .collect();
    let space = |i: usize| fields.get(i)?.parse::<u64>().ok()?.checked_mul(1024);
    let display = |key: &str| {
        optional(&["shell", "wm", key])
            .lines()
            .last()?
            .split_once(": ")
            .map(|v| v.1.to_owned())
    };
    let uptime = optional(&["shell", "cat", "/proc/uptime"])
        .split_whitespace()
        .next()
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v as u64);
    let level = battery(&b, "level")
        .zip(battery(&b, "scale"))
        .and_then(|(l, s)| l.checked_mul(100)?.checked_div(s));
    Ok(
        json!({"manufacturer":prop(&p,"ro.product.manufacturer"),"model":prop(&p,"ro.product.model"),"product":prop(&p,"ro.product.name"),"android":prop(&p,"ro.build.version.release"),"api":prop(&p,"ro.build.version.sdk"),"build":prop(&p,"ro.build.display.id"),"patch":prop(&p,"ro.build.version.security_patch"),"abi":prop(&p,"ro.product.cpu.abi"),"battery":level,"charge":battery(&b,"status"),"health":battery(&b,"health"),"temperature":battery(&b,"temperature").map(|v|v as f64/10.),"capacity":space(1),"available":space(3),"resolution":display("size"),"density":display("density"),"uptime":uptime}),
    )
}
fn endpoint(s: &str) -> Result<SocketAddr> {
    let addr = s.parse::<SocketAddr>().map_err(|_| "invalid")?;
    let ip = addr.ip().to_canonical();
    if addr.port() == 0
        || ip.is_unspecified()
        || ip.is_multicast()
        || ip.is_loopback()
        || ip == std::net::Ipv4Addr::BROADCAST
    {
        return Err("invalid");
    }
    Ok(addr)
}
fn acknowledged(kind: &str, addr: SocketAddr, msg: &str) -> bool {
    let msg = msg.trim();
    let value = match kind {
        "pair" => {
            let Some(reply) = msg
                .strip_prefix("Enter pairing code:")
                .unwrap_or(msg)
                .trim_start()
                .strip_prefix("Successfully paired to ")
            else {
                return false;
            };
            match reply.split_once(" [guid=") {
                Some((endpoint, id))
                    if id.ends_with(']') && id.len() > 1 && !id.contains(['\n', '\r']) =>
                {
                    Some(endpoint)
                }
                _ => Some(reply),
            }
        }
        "connect" => msg
            .strip_prefix("connected to ")
            .or_else(|| msg.strip_prefix("already connected to ")),
        "disconnect" => msg.strip_prefix("disconnected "),
        _ => None,
    };
    value.and_then(|v| endpoint(v).ok()) == Some(addr)
}
pub fn wireless(j: &Job) -> Result<Value> {
    let r = &j.request;
    r.confirm()?;
    let k = r.kind.as_str();
    let addr = r.field("endpoint")?;
    let requested = endpoint(addr)?;
    if k == "disconnect" && j.refresh()?.serial != addr {
        return Err("target");
    }
    let input = if k == "pair" {
        let code = r.field("code")?;
        if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
            return Err("invalid");
        }
        Some(format!("{code}\n"))
    } else {
        None
    };
    let tool = Tool::load(j.db, "adb")?;
    if k == "disconnect" {
        j.authorize(k, "endpointWarn", addr)?;
    } else {
        crate::native_confirm(j.db, k, "endpointWarn", addr)?;
    }
    j.check()?;
    if !adb_server::compatible() {
        return Err("server");
    }
    let path = tool.verified(&j.cancel)?;
    if k == "disconnect" && j.refresh()?.serial != addr {
        return Err("target");
    }
    let out = run(
        path,
        vec![k.into(), addr.into()],
        45,
        &j.cancel,
        input.as_deref().map(str::as_bytes),
        None,
    )?;
    let msg = String::from_utf8_lossy(&out);
    if !acknowledged(k, requested, &msg) {
        return Err("verify");
    }
    if k == "pair" {
        return Ok(Value::Null);
    }
    for _ in 0..8 {
        j.check()?;
        let snap = discover_devices(&j.devices);
        if snap.observation == DiscoveryObservation::Fresh {
            let state = snap
                .devices
                .iter()
                .filter(|d| endpoint(&d.serial).ok() == Some(requested))
                .max_by_key(|d| d.state != DeviceState::Disconnected)
                .map(|d| &d.state);
            if (k == "connect" && state == Some(&DeviceState::Authorized))
                || (k == "disconnect" && matches!(state, None | Some(DeviceState::Disconnected)))
            {
                return Ok(Value::Null);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    Err("verify")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_fabricated_facts() {
        assert_eq!(
            prop("[ro.build.version.sdk]: [34]", "ro.build.version.sdk"),
            Some("34")
        );
        assert_eq!(battery("  status: 2", "health"), None);
    }
    #[test]
    fn wireless_requires_positive_response_for_requested_peer() {
        let a = endpoint("192.0.2.1:1234").unwrap();
        for (k, msg) in [
            (
                "pair",
                "Enter pairing code: Successfully paired to 192.0.2.1:1234 [guid=fixture]",
            ),
            ("connect", "connected to 192.0.2.1:1234"),
            ("connect", "already connected to 192.0.2.1:1234"),
            ("disconnect", "disconnected 192.0.2.1:1234"),
        ] {
            assert!(acknowledged(k, a, msg));
            assert!(!acknowledged(k, a, &msg.replace("1234", "12345")));
            assert!(!acknowledged(k, a, "failed to connect to 192.0.2.1:1234"));
        }
    }
    #[test]
    fn literal_endpoints_only() {
        for a in [
            "localhost:5555",
            "127.0.0.1:12",
            "[::ffff:127.0.0.1]:5555",
            "255.255.255.255:5555",
            "-a",
            "192.168.1.1:0",
            "::",
            "1.2.3.4:5;id",
        ] {
            assert!(endpoint(a).is_err())
        }
        assert!(endpoint("192.168.1.2:40000").is_ok())
    }
}
