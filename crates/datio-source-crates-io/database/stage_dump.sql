CREATE SCHEMA crates_io_stage;
DO $$
DECLARE
    t text;
BEGIN
    FOREACH t IN ARRAY string_to_array(current_setting('datio.dump_catalog'), ',') LOOP
        EXECUTE format('CREATE TABLE crates_io_stage.%I (LIKE crates_io.%I INCLUDING ALL)', t, t);
    END LOOP;
END $$;

-- Route COPY directly into the replacement months, then bulk-build their keys.
CREATE TABLE crates_io_stage.version_downloads
    (LIKE crates_io.version_downloads) PARTITION BY RANGE (date);
SELECT crates_io.create_download_months('crates_io_stage', (current_date + 1));
