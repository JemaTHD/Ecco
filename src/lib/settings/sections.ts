import type { Component } from "svelte";
import { FolderOpen, SlidersHorizontal, Palette, Keyboard, Info, Languages } from "@lucide/svelte";
import LibrarySettings from "./LibrarySettings.svelte";
import AppearanceSettings from "./AppearanceSettings.svelte";
import ShortcutsSettings from "./ShortcutsSettings.svelte";
import AboutSettings from "./AboutSettings.svelte";
import EqualizerSettings from "./EqualizerSettings.svelte";
import GaplessSettings from "./GaplessSettings.svelte";
import LanguageSettings from "./LanguageSettings.svelte";

export interface SettingsSection {
  id: string;
  /** Translation keys (see ../i18n/locales). */
  label: string;
  icon: Component<any>;
  /** One or more cards shown under the section's tab, in order. */
  panels: { title: string; component: Component<any> }[];
}

/**
 * Settings page layout. Each tab renders its panels top to bottom; a tab with
 * no panels is hidden. To add a setting, write a component in this folder and
 * push it into the right tab's `panels`.
 */
export const sections: SettingsSection[] = [
  {
    id: "library",
    label: "settings.library",
    icon: FolderOpen,
    panels: [{ title: "settings.folders", component: LibrarySettings }],
  },
  {
    id: "playback",
    label: "settings.playback",
    icon: SlidersHorizontal,
    panels: [
      { title: "settings.equalizer", component: EqualizerSettings },
      { title: "settings.gapless", component: GaplessSettings },
    ],
  },
  {
    id: "language",
    label: "settings.language",
    icon: Languages,
    panels: [{ title: "settings.languageTitle", component: LanguageSettings }],
  },
  {
    id: "appearance",
    label: "settings.appearance",
    icon: Palette,
    panels: [{ title: "settings.appIcon", component: AppearanceSettings }],
  },
  {
    id: "shortcuts",
    label: "settings.shortcuts",
    icon: Keyboard,
    panels: [{ title: "settings.keyboardShortcuts", component: ShortcutsSettings }],
  },
  {
    id: "about",
    label: "settings.about",
    icon: Info,
    panels: [{ title: "Ecco", component: AboutSettings }],
  },
];
