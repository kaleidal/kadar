-- When the clip behind a share was recorded and which game it came from, so
-- every signed-in device can list it next to its own clips without doubles.
ALTER TABLE "share" ADD COLUMN "recordedAt" INTEGER;
ALTER TABLE "share" ADD COLUMN "gameId" TEXT;
UPDATE "share" SET "recordedAt" = "createdAt" WHERE "recordedAt" IS NULL;
