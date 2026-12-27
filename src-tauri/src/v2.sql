-- Only non-sensitive job metadata belongs here. Never store file names or serials.
ALTER TABLE jobs ADD COLUMN issue TEXT;
ALTER TABLE jobs ADD COLUMN item_count INTEGER;
CREATE INDEX jobs_by_kind ON jobs(kind, created);
INSERT INTO evidence(manufacturer, model, android, transport, capability, environment, level, notes)
VALUES
 ('Google','Pixel 5','14','USB','facts','Windows x64 · ADB 37.0.3','verified','docs/validation.md'),
 ('Google','Pixel 5','14','USB','packages','Windows x64 · ADB 37.0.3','verified','docs/validation.md'),
 ('Google','Pixel 5','14','USB','fixtureTransfer','Windows x64 · ADB 37.0.3','verified','docs/validation.md'),
 ('Google','Pixel 5','14','USB','videoProbe','Windows x64 · scrcpy 5.0.1','verified','docs/validation.md');
PRAGMA user_version=2;
