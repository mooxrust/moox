ANALYZE crates_io_stage.crates, crates_io_stage.versions;

DO $$
DECLARE
    first_day date;
    m date;
    next_month date;
    child text;
    t text;
BEGIN
    SELECT min(date) INTO first_day FROM crates_io_stage.version_downloads;
    IF first_day IS NULL THEN
        RAISE EXCEPTION 'Empty crates.io download window';
    END IF;
    m := date_trunc('month', first_day)::date;
    -- The archive stores only the three stable download fields.
    FOR t IN SELECT attname FROM pg_attribute
             WHERE attrelid = 'crates_io_stage.version_downloads'::regclass
               AND attnum > 0 AND NOT attisdropped
               AND attname NOT IN ('date', 'downloads', 'version_id')
    LOOP
        EXECUTE format('ALTER TABLE crates_io_stage.version_downloads DROP COLUMN %I', t);
    END LOOP;
    FOR child IN SELECT relname FROM pg_class
                 WHERE relnamespace = 'crates_io_stage'::regnamespace
                   AND relispartition AND relkind = 'r'
                   AND relname < ('downloads_' || to_char(m, 'YYYYMM'))
    LOOP
        EXECUTE format('DROP TABLE crates_io_stage.%I', child);
    END LOOP;
    ALTER TABLE crates_io_stage.version_downloads ADD PRIMARY KEY (version_id, date);

    -- An archive writer finishes its current day or yields before this copy.
    PERFORM pg_advisory_xact_lock(1940317, 2);
    INSERT INTO crates_io_stage.version_downloads (version_id, downloads, date)
        SELECT version_id, downloads, date FROM crates_io.version_downloads
        WHERE date >= m AND date < first_day;

    -- Never wait behind a long reader with an exclusive lock queued.
    SET LOCAL lock_timeout = '2s';
    LOCK TABLE crates_io.dump_import IN ACCESS EXCLUSIVE MODE;
    LOCK TABLE ONLY crates_io.version_downloads IN ACCESS EXCLUSIVE MODE;
    WHILE m <= current_date + 1 LOOP
        child := 'downloads_' || to_char(m, 'YYYYMM');
        next_month := m + INTERVAL '1 month';
        EXECUTE format('DROP TABLE IF EXISTS crates_io.%I', child);
        EXECUTE format('ALTER TABLE crates_io_stage.version_downloads DETACH PARTITION crates_io_stage.%I', child);
        EXECUTE format('ALTER TABLE crates_io_stage.%I SET SCHEMA crates_io', child);
        EXECUTE format('ALTER TABLE crates_io.version_downloads ATTACH PARTITION crates_io.%I
                        FOR VALUES FROM (%L) TO (%L)', child, m, next_month);
        m := next_month;
    END LOOP;
    FOREACH t IN ARRAY string_to_array(current_setting('datio.dump_catalog'), ',') LOOP
        EXECUTE format('DROP TABLE crates_io.%I', t);
        EXECUTE format('ALTER TABLE crates_io_stage.%I SET SCHEMA crates_io', t);
    END LOOP;
    DROP TABLE crates_io_stage.version_downloads;
    DROP SCHEMA crates_io_stage;
    TRUNCATE crates_io.dump_import, crates_io.pending_crates;
    DELETE FROM crates_io.sync_state WHERE name IN ('changes', 'index', 'crates', 'versions', 'finalized');
    INSERT INTO crates_io.sync_state (name, through_at)
        VALUES ('download-archive', first_day::timestamp AT TIME ZONE 'UTC')
        ON CONFLICT (name) DO NOTHING;
END $$;
