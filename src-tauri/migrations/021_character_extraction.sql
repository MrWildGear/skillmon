CREATE TABLE IF NOT EXISTS character_extraction_settings (
  character_id INTEGER PRIMARY KEY REFERENCES characters(character_id) ON DELETE CASCADE,
  master_plan_id INTEGER REFERENCES skill_plans(plan_id) ON DELETE SET NULL,
  extraction_plan_id INTEGER REFERENCES skill_plans(plan_id) ON DELETE SET NULL,
  last_notified_extractions INTEGER NOT NULL DEFAULT 0
);
