-- How many days a share's link lasts once it's uploaded, as its owner chose.
-- NULL means it never expires. Shares from before this ask for their plan's
-- default, which is what they got.
ALTER TABLE "share" ADD COLUMN "days" INTEGER;
