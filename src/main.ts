import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "@fontsource/jetbrains-mono/500.css";
import "./app.css";
import { mount } from "svelte";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App.svelte";
import Toast from "./ui/Toast.svelte";

const target = document.getElementById("app");
const notifications = getCurrentWindow().label === "toast";
if (notifications) document.documentElement.toggleAttribute("data-overlay", true);
if (target) mount(notifications ? Toast : App, { target });
