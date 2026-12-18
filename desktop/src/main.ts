import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { apply, normalize } from "@bespex/themes";

const target = document.getElementById("app");
if (!target) throw new Error("missing #app element");

// Style from the kit, as in every be spex app; the colours are Daylet's own two themes (themes.css),
// Sonne in a light and Venus in a dark system, until they are part of the kit and its picker.
apply(normalize({ theme: "auto" }));
const dark = window.matchMedia("(prefers-color-scheme: dark)");
const scheme = () => (document.documentElement.dataset.sxTheme = dark.matches ? "venus" : "sonne");
scheme();
dark.addEventListener("change", scheme);

mount(App, { target });
