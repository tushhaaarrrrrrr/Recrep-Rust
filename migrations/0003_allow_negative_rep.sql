-- Allow reputation to go negative so corrections don't fail.
-- The reputation column had a CHECK (reputation >= 0) that would reject
-- manual point deductions and legitimate recalculations.
ALTER TABLE staff_member DROP CONSTRAINT IF EXISTS staff_member_reputation_check;
