// Application entry point: mounts the root Svelte 5 component into `#app`.
// Uygulama giriş noktası: kök Svelte 5 bileşenini `#app` içine bağlar.
import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";

const hedef = document.getElementById("app");
if (!hedef) {
  throw new Error("#app bulunamadı");
}

mount(App, { target: hedef });
