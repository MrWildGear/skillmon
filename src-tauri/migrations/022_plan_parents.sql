ALTER TABLE skill_plans ADD COLUMN parent_plan_id INTEGER REFERENCES skill_plans(plan_id) ON DELETE SET NULL;
ALTER TABLE skill_plans ADD COLUMN parent_sort_order INTEGER NOT NULL DEFAULT 0;

CREATE INDEX IF NOT EXISTS idx_skill_plans_parent ON skill_plans(parent_plan_id);
