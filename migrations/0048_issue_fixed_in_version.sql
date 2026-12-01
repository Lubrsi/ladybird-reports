-- The earliest Ladybird release that ships an issue's fix, after which every later release has it too. Crash reports
-- with the issue's stack signature from an older release are linked to it, and ones from that release or later are
-- shown as possible regressions.

ALTER TABLE public.issues ADD COLUMN fixed_in_version text;

ALTER TABLE public.issues ADD CONSTRAINT issues_fixed_in_version_valid
    CHECK (fixed_in_version ~ '^[0-9]{4}\.[0-9]{1,3}\.[0-9]{1,4}$');
