# RC3 acceptance decision

**R1 NOT READY — BLOCKED BY EXPLICITLY LISTED ITEMS**

This checklist applies only to [the RC3 source](R1_RELEASE_CANDIDATE.md). The [issue register](../R1_FINALIZATION.md) gives owners and completion tests. An open item prevents release.

| Gate | Status | Evidence or outstanding condition |
|---|---|---|
| 1. Full product acceptance | IN PROGRESS | [SPEC](../../SPEC.md) and [acceptance cases](../acceptance.md) still mark partial capabilities. Close or formally adjudicate every open requirement. |
| 2. Automated engineering checks | COMPLETE | [Results](R1_AUTOMATED_VERIFICATION.md) cover local and both hosted contexts. The distinct distribution gate fails. |
| 3. Critical and high defects | IN PROGRESS | Corrected source-path checks have regression coverage. Independent triage and physical failure tests must confirm no unresolved critical or high defects. |
| 4. Physical Android | BLOCKED | [Lab matrix](PHYSICAL_DEVICE_QUALIFICATION.md) needs actual device observations. |
| 5. Native MTP reliability | BLOCKED | Both providers need M1–M4, including terminal state and eventual release after interruption. |
| 6. Compatibility | BLOCKED | Bind every supported claim to a dated passing row or explicitly withhold it. |
| 7. Third-party distribution | REQUIRES HUMAN ACTION | [Six open native decisions](LICENSE_CLEARANCE.md), final package attribution, source delivery and gate rerun. |
| 8. Security and privacy | REQUIRES HUMAN ACTION | [Residual risks](../../SECURITY.md) require independent review and recorded resolution or owner acceptance. |
| 9. Fresh candidate | COMPLETE | [Private artifacts](ARTIFACT_MANIFEST.md) are revision-specific. Clean-room repeatability and signed-byte verification remain under gate 10. |
| 10. Signing and distribution | REQUIRES HUMAN ACTION | Approved version, channels, credentials, clean rebuild, signed verification and client I1–I4 still required. |
| 11. Documentation | COMPLETE | [Handoff](../../HANDOFF.md), source record, known limitations, case cards and owner actions synchronized for this candidate. |
| 12. Independent human review | REQUIRES HUMAN ACTION | Independent maintainers must inspect PR #1 and the incremental PR #2 separately and document disposition. No self-approval. |

Retain private evidence with a revision, time, artifact digest, environment, expected and observed result and responsible reviewer. After any source, toolchain, installer or signing change, repeat affected checks and replace evidence explicitly. Publication needs a separate owner decision.
