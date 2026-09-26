import { startTransition, useEffect, useMemo, useState } from 'react';

import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import type { NotificationSettingResponse } from '@/generated/types';
import {
  useNotificationSettings,
  useUpdateNotificationSetting,
} from '@/hooks/tauri/useNotificationSettings';
import { NOTIFICATION_TYPES } from '@/lib/notificationTypes';

interface NotificationSettingsProps {
  characterId: number | null;
}

interface NotificationRowProps {
  id: string;
  title: string;
  description: string;
  enabled: boolean;
  onToggle: (enabled: boolean) => void;
  disabled: boolean;
  children?: React.ReactNode;
}

function NotificationRow({
  id,
  title,
  description,
  enabled,
  onToggle,
  disabled,
  children,
}: NotificationRowProps) {
  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between">
        <div className="space-y-0.5 flex-1">
          <Label htmlFor={id} className="text-base">
            {title}
          </Label>
          <p className="text-sm text-muted-foreground">{description}</p>
        </div>
        <Switch
          id={id}
          checked={enabled}
          onCheckedChange={onToggle}
          disabled={disabled}
        />
      </div>
      {enabled && children}
    </div>
  );
}

function SkillQueueLowRow({
  characterId,
  setting,
}: {
  characterId: number;
  setting: NotificationSettingResponse | undefined;
}) {
  const updateSetting = useUpdateNotificationSetting();

  const getThresholdFromConfig = (configString?: string | null) => {
    if (!configString) return 24;
    try {
      const parsed = JSON.parse(configString) as { threshold_hours?: unknown };
      return typeof parsed.threshold_hours === 'number'
        ? parsed.threshold_hours
        : 24;
    } catch {
      return 24;
    }
  };

  const computedEnabled = useMemo(() => setting?.enabled ?? false, [setting]);
  const computedThresholdHours = useMemo(
    () => getThresholdFromConfig(setting?.config),
    [setting]
  );

  const [enabled, setEnabled] = useState(computedEnabled);
  const [thresholdHours, setThresholdHours] = useState(computedThresholdHours);

  useEffect(() => {
    if (setting) {
      startTransition(() => {
        setEnabled(setting.enabled);
        setThresholdHours(getThresholdFromConfig(setting.config));
      });
    } else {
      startTransition(() => {
        setEnabled(false);
        setThresholdHours(24);
      });
    }
  }, [setting]);

  const handleToggle = (newEnabled: boolean) => {
    setEnabled(newEnabled);
    updateSetting.mutate({
      characterId,
      notificationType: NOTIFICATION_TYPES.SKILL_QUEUE_LOW,
      enabled: newEnabled,
      config: newEnabled ? { threshold_hours: thresholdHours } : undefined,
    });
  };

  const handleThresholdChange = (value: string) => {
    const numValue = parseInt(value, 10);
    if (!isNaN(numValue) && numValue > 0) {
      setThresholdHours(numValue);
      if (enabled) {
        updateSetting.mutate({
          characterId,
          notificationType: NOTIFICATION_TYPES.SKILL_QUEUE_LOW,
          enabled: true,
          config: { threshold_hours: numValue },
        });
      }
    }
  };

  return (
    <NotificationRow
      id="skill-queue-low"
      title="Skill Queue Low"
      description="Get notified when your skill queue falls below a certain time threshold"
      enabled={enabled}
      onToggle={handleToggle}
      disabled={updateSetting.isPending}
    >
      <div className="ml-0 space-y-2">
        <Label htmlFor="threshold-hours" className="text-sm">
          Threshold (hours)
        </Label>
        <Input
          id="threshold-hours"
          type="number"
          min="1"
          value={thresholdHours}
          onChange={(e) => handleThresholdChange(e.target.value)}
          disabled={updateSetting.isPending}
          className="w-32"
        />
        <p className="text-xs text-muted-foreground">
          You will be notified when your skill queue has less than this many
          hours remaining
        </p>
      </div>
    </NotificationRow>
  );
}

function ExtractionReadyRow({
  characterId,
  setting,
}: {
  characterId: number;
  setting: NotificationSettingResponse | undefined;
}) {
  const updateSetting = useUpdateNotificationSetting();
  const enabled = updateSetting.isPending
    ? (updateSetting.variables?.enabled ?? false)
    : (setting?.enabled ?? false);

  return (
    <NotificationRow
      id="skill-extraction-ready"
      title="Skill Extractor Ready"
      description="Get notified when your Extraction Plan has at least 500,000 eligible SP and you can use a Skill Extractor"
      enabled={enabled}
      onToggle={(newEnabled) =>
        updateSetting.mutate({
          characterId,
          notificationType: NOTIFICATION_TYPES.SKILL_EXTRACTION_READY,
          enabled: newEnabled,
        })
      }
      disabled={updateSetting.isPending}
    />
  );
}

export function NotificationSettings({
  characterId,
}: NotificationSettingsProps) {
  const { data: settings = [] } = useNotificationSettings(characterId);

  if (!characterId) {
    return (
      <div className="p-4 text-muted-foreground">
        Select a character to configure notifications
      </div>
    );
  }

  const find = (type: string) =>
    settings.find((s) => s.notification_type === type);

  return (
    <div className="p-4 space-y-6 bg-card h-full">
      <div>
        <h3 className="h-section mb-4">Notification Settings</h3>
        <div className="space-y-4">
          <SkillQueueLowRow
            characterId={characterId}
            setting={find(NOTIFICATION_TYPES.SKILL_QUEUE_LOW)}
          />
          <ExtractionReadyRow
            characterId={characterId}
            setting={find(NOTIFICATION_TYPES.SKILL_EXTRACTION_READY)}
          />
        </div>
      </div>
    </div>
  );
}
