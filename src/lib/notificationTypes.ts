// Must match the NOTIFICATION_TYPE_* constants in src-tauri/src/notifications/checkers/
export const NOTIFICATION_TYPES = {
  SKILL_QUEUE_LOW: 'skill_queue_low',
  SKILL_EXTRACTION_READY: 'skill_extraction_ready',
} as const;

export type NotificationType =
  (typeof NOTIFICATION_TYPES)[keyof typeof NOTIFICATION_TYPES];
