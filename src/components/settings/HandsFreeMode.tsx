import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettings } from "../../hooks/useSettings";

interface HandsFreeModeProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const HandsFreeMode: React.FC<HandsFreeModeProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    const enabled = getSetting("hands_free_mode") ?? false;

    return (
      <ToggleSwitch
        checked={enabled}
        onChange={(enabled) => updateSetting("hands_free_mode", enabled)}
        isUpdating={isUpdating("hands_free_mode")}
        label={t("settings.advanced.handsFreeMode.label")}
        description={t("settings.advanced.handsFreeMode.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  },
);
