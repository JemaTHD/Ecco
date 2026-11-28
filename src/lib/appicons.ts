import ocean from "../assets/app-icons/ecco-ocean.png";
import menthe from "../assets/app-icons/ecco-menthe.png";
import or from "../assets/app-icons/ecco-or.png";
import { invoke } from "./api";

export type AppIcon = "ocean" | "menthe" | "or";
export const APP_ICONS: { id: AppIcon; label: string; src: string }[] = [
  { id: "ocean", label: "icon.ocean", src: ocean },
  { id: "menthe", label: "icon.mint", src: menthe },
  { id: "or", label: "icon.gold", src: or },
];
export const iconSrc = (id: AppIcon) => (APP_ICONS.find((i) => i.id === id) ?? APP_ICONS[0]).src;
export const loadAppIcon = () => invoke<AppIcon>("get_app_icon").catch(() => "ocean" as AppIcon);
export const saveAppIcon = (choice: AppIcon) => invoke("set_app_icon", { choice });
