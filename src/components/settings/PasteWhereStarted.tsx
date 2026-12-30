import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useOsType } from "../../hooks/useOsType";
import { useSettings } from "../../hooks/useSettings";

interface PasteWhereStartedProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const PasteWhereStarted: React.FC<PasteWhereStartedProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const osType = useOsType();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    const enabled = getSetting("paste_where_started") ?? false;

    if (osType !== "windows") {
      return null;
    }

    return (
      <ToggleSwitch
        checked={enabled}
        onChange={(enabled) => updateSetting("paste_where_started", enabled)}
        isUpdating={isUpdating("paste_where_started")}
        label={t("settings.advanced.pasteWhereStarted.label")}
        description={t("settings.advanced.pasteWhereStarted.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  },
);
