ALTER TABLE "mods" ADD COLUMN "file_size" INTEGER NOT NULL;
-- #[toasty::breakpoint]
ALTER TABLE "mods" ADD COLUMN "time_created" INTEGER NOT NULL;
-- #[toasty::breakpoint]
ALTER TABLE "mods" ADD COLUMN "time_updated" INTEGER NOT NULL;
