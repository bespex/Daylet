import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { apply, normalize } from "@bespex/themes";

const target = document.getElementById("app");
if (!target) throw new Error("missing #app element");

// Colour theme and style from the kit, as in every be spex app. Until the settings exist: Dune, the
// warm light theme with an amber accent, closest to Daylet's sun gold.
apply(normalize({ theme: "paper" }));

mount(App, { target });
