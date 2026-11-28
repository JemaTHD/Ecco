import { mount } from "svelte";
import "../app.css";
import Mini from "./Mini.svelte";

export default mount(Mini, { target: document.getElementById("app")! });
