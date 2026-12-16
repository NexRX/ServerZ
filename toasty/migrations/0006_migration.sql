ALTER TABLE "servers" ADD COLUMN "data_path" TEXT NOT NULL;
-- #[toasty::breakpoint]
ALTER TABLE "launch_params" DROP COLUMN "profile_path";
-- #[toasty::breakpoint]
ALTER TABLE "launch_params" DROP COLUMN "config_filepath";
-- #[toasty::breakpoint]
ALTER TABLE "launch_params" DROP COLUMN "mission_path";
-- #[toasty::breakpoint]
ALTER TABLE "launch_params" DROP COLUMN "battleye_path";
-- #[toasty::breakpoint]
ALTER TABLE "launch_params" ADD COLUMN "data_path" TEXT NOT NULL;
