PRAGMA foreign_keys = OFF;
-- #[toasty::breakpoint]
CREATE TABLE "_toasty_new_launch_params" (
    "id" INTEGER NOT NULL,
    "created_at" TEXT NOT NULL,
    "updated_at" TEXT NOT NULL,
    "data_path" TEXT NOT NULL,
    "port" INTEGER NOT NULL,
    "cpu_count" INTEGER NOT NULL,
    "do_logs" BOOLEAN NOT NULL,
    "admin_logs" BOOLEAN NOT NULL,
    "net_logs" BOOLEAN NOT NULL,
    "freeze_check" BOOLEAN NOT NULL,
    "file_patching" BOOLEAN NOT NULL,
    "limit_fps" INTEGER NOT NULL,
    "storage_path" TEXT,
    "server_id" INTEGER NOT NULL,
    PRIMARY KEY ("id")
);
-- #[toasty::breakpoint]
INSERT INTO "_toasty_new_launch_params" ("id", "created_at", "updated_at", "data_path", "port", "cpu_count", "do_logs", "admin_logs", "net_logs", "freeze_check", "file_patching", "limit_fps", "storage_path", "server_id") SELECT "id", "created_at", "updated_at", "data_path", "port", "cpu_count", "do_logs", "admin_logs", "net_logs", "freeze_check", "file_patching", "limit_fps", "storage_path", "server_id" FROM "launch_params";
-- #[toasty::breakpoint]
DROP TABLE "launch_params";
-- #[toasty::breakpoint]
ALTER TABLE "_toasty_new_launch_params" RENAME TO "launch_params";
-- #[toasty::breakpoint]
PRAGMA foreign_keys = ON;
-- #[toasty::breakpoint]
ALTER TABLE "mods" ADD COLUMN "display_name" TEXT NOT NULL;
-- #[toasty::breakpoint]
ALTER TABLE "mods" ADD COLUMN "tags" TEXT NOT NULL;
-- #[toasty::breakpoint]
ALTER TABLE "mods" ADD COLUMN "description" TEXT;
-- #[toasty::breakpoint]
ALTER TABLE "mods" ADD COLUMN "thumbnail" TEXT NOT NULL;
