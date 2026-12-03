"use strict";

const invoke = window.__TAURI__.core.invoke;
const byId = (id) => document.getElementById(id);
const icons = {
  code: '<path d="m8 6-6 6 6 6m8-12 6 6-6 6m-3-15-2 18"/>',
  github: '<path d="M9 20c-5 1-5-3-7-3m14 5v-4c0-1-.3-2-1-2.5 3-.4 6-1.5 6-6.5a5 5 0 0 0-1.5-3.5A5 5 0 0 0 19 2s-1.5-.5-4 1a13 13 0 0 0-6 0C6.5 1.5 5 2 5 2a5 5 0 0 0-.5 3.5A5 5 0 0 0 3 9c0 5 3 6.1 6 6.5-.7.5-1 1.5-1 2.5v4"/>',
  linkedin: '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M7 10v7m0-10v.1M11 17v-7m0 3a3 3 0 0 1 6 0v4"/>',
  x: '<path fill="currentColor" stroke="none" d="M18.901 1.153h3.68l-8.04 9.19L24 22.846h-7.406l-5.8-7.584-6.638 7.584H.474l8.6-9.83L0 1.154h7.594l5.243 6.932ZM17.61 20.644h2.039L6.486 3.24H4.298Z"/>',
  user: '<circle cx="12" cy="7" r="4"/><path d="M4 21v-2a8 8 0 0 1 16 0v2"/>',
  globe: '<circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/>',
  mail: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="m3 6 9 7 9-7"/>',
};

function showError(error) {
  byId("about-error").textContent = String(error);
}

async function openLink(section, link) {
  byId("about-error").textContent = "";
  try {
    await invoke("open_link", { section, link });
  } catch (error) {
    showError(error);
  }
}

function render(view) {
  byId("icon").src = `data:image/svg+xml,${encodeURIComponent(view.icon)}`;
  byId("name").textContent = view.name;
  byId("version").textContent = `Version ${view.version}`;
  byId("tagline").textContent = view.tagline;
  byId("copyright").textContent = view.copyright;
  byId("sections").replaceChildren(
    ...view.sections.map(({ title, links }, sectionIndex) => {
      const section = document.createElement("section");
      section.className = "about-links";
      const heading = document.createElement("h2");
      heading.id = `section-${sectionIndex}`;
      heading.textContent = title;
      section.setAttribute("aria-labelledby", heading.id);
      const list = document.createElement("ul");
      list.replaceChildren(...links.map(({ label, icon }, linkIndex) => {
        const row = document.createElement("li");
        const button = document.createElement("button");
        button.type = "button";
        const symbol = document.createElementNS("http://www.w3.org/2000/svg", "svg");
        symbol.setAttribute("viewBox", "0 0 24 24");
        symbol.setAttribute("aria-hidden", "true");
        symbol.innerHTML = icons[icon] ?? "";
        const text = document.createElement("span");
        text.textContent = label;
        const arrow = document.createElement("span");
        arrow.className = "about-arrow";
        arrow.textContent = "↗";
        arrow.setAttribute("aria-hidden", "true");
        button.append(symbol, text, arrow);
        button.addEventListener("click", () => openLink(sectionIndex, linkIndex));
        row.append(button);
        return row;
      }));
      section.append(heading, list);
      return section;
    }),
  );
}

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") invoke("close_window").catch(showError);
});

function renderUpdate(view) {
  byId("about-update").hidden = view === null;
  if (view === null) return;
  byId("update-text").textContent = view.text;
  const button = byId("update-button");
  button.hidden = view.button === null;
  button.textContent = view.button?.label ?? "";
  button.classList.toggle("primary", view.button?.step === "download" || view.button?.step === "install");
  button.onclick = view.button ? () => runUpdate(view.button.step) : null;
}

async function refreshUpdate() {
  renderUpdate(await invoke("about_update"));
}

async function runUpdate(step) {
  byId("about-error").textContent = "";
  try {
    await invoke("update", { step });
    await refreshUpdate();
  } catch (error) {
    showError(error);
  }
}

async function load() {
  try {
    render(await invoke("about_view"));
    await refreshUpdate();
    await runUpdate("check");
  } catch (error) {
    showError(error);
  }
  const poll = setInterval(() => refreshUpdate().catch(showError), 1000);
  window.addEventListener("pagehide", () => clearInterval(poll), { once: true });
}

load();
