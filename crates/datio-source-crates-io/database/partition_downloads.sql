-- Run once with the archive writer and dump importer stopped. Reads remain
-- possible during the copy. Never copy a moving archive cursor.
LOCK TABLE crates_io.version_downloads IN SHARE MODE;

CREATE FUNCTION crates_io.create_download_months(target_schema name, last_month date)
RETURNS void LANGUAGE plpgsql AS $$
DECLARE
    m date := DATE '2014-11-01';
    next_month date;
BEGIN
    WHILE m <= last_month LOOP
        next_month := m + INTERVAL '1 month';
        -- The explicit check survives DETACH, so ATTACH needs no table scan.
        EXECUTE format(
            'CREATE TABLE %I.%I PARTITION OF %I.version_downloads
             (CHECK (date >= %L::date AND date < %L::date))
             FOR VALUES FROM (%L) TO (%L)',
            target_schema, 'downloads_' || to_char(m, 'YYYYMM'), target_schema,
            m, next_month, m, next_month);
        m := next_month;
    END LOOP;
END $$;

CREATE SCHEMA crates_io_upgrade;
CREATE TABLE crates_io_upgrade.version_downloads
    (LIKE crates_io.version_downloads) PARTITION BY RANGE (date);
SELECT crates_io.create_download_months('crates_io_upgrade',
    greatest(current_date, (SELECT max(date) FROM crates_io.version_downloads)));
INSERT INTO crates_io_upgrade.version_downloads SELECT * FROM crates_io.version_downloads;
ALTER TABLE crates_io_upgrade.version_downloads ADD PRIMARY KEY (version_id, date);
DROP TABLE crates_io.version_downloads;
DO $$
DECLARE
    child regclass;
BEGIN
    FOR child IN SELECT inhrelid FROM pg_inherits
                 WHERE inhparent = 'crates_io_upgrade.version_downloads'::regclass
    LOOP
        EXECUTE format('ALTER TABLE %s SET SCHEMA crates_io', child);
    END LOOP;
END $$;
ALTER TABLE crates_io_upgrade.version_downloads SET SCHEMA crates_io;
DROP SCHEMA crates_io_upgrade;
