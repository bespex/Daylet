import { mount } from "svelte";
import App from "./App.svelte";
import Planner from "./Planner.svelte";
import "./app.css";
import { apply, normalize } from "@bespex/themes";

const target = document.getElementById("app");
if (!target) throw new Error("missing #app element");

// Colours and style from the kit, as in every be spex app: "auto" is Sonne in a light and Venus in a
// dark system. No picker yet (Einstellungen is a placeholder).
apply(normalize({ theme: "auto" }));

// one page for both windows: the planner is opened with `#planner` (src-tauri/src/planner.rs)
mount(/^#planner(\/|$)/.test(location.hash) ? Planner : App, { target });
