-- When the running phase ends, as unix seconds; NULL while paused or idle. The phone uses it to
-- work out what finished while Android had the app killed.
ALTER TABLE timer_state ADD COLUMN ends_at INTEGER;
