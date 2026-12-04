import { useEffect, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Appearance } from "../types";

function loadAppearance(): Appearance {
  try {
    return localStorage.getItem("haven-appearance") === "dark" ? "dark" : "light";
  } catch (error) {
    console.error("Could not read the saved appearance preference.", error);
    return "light";
  }
}

export function useAppearance() {
  const [appearance, setAppearance] = useState<Appearance>(loadAppearance);
  const [nativeThemeError, setNativeThemeError] = useState("");

  useEffect(() => {
    document.documentElement.dataset.theme = appearance;

    try {
      localStorage.setItem("haven-appearance", appearance);
    } catch (error) {
      console.error("Could not save the appearance preference.", error);
    }

    if (!isTauri()) return;

    void getCurrentWindow()
      .setTheme(appearance)
      .then(() => setNativeThemeError(""))
      .catch((error: unknown) => {
        console.error("Could not update the native window theme.", error);
        setNativeThemeError("The app window could not apply this appearance.");
      });
  }, [appearance]);

  return { appearance, setAppearance, nativeThemeError };
}
