"use strict";

const invoke = window.__TAURI__.core.invoke;
const byId = (id) => document.getElementById(id);
const list = byId("durations");
const session = { input: byId("session-input"), error: byId("start-error") };
const duration = { input: byId("duration-input"), error: byId("add-error") };

function showError(field, error) {
  field.error.textContent = String(error);
  field.input.setAttribute("aria-invalid", "true");
  field.input.focus();
}

function clearError(field) {
  field.error.textContent = "";
  field.input.removeAttribute("aria-invalid");
}

for (const field of [session, duration]) {
  field.input.addEventListener("input", () => clearError(field));
}

function render(view) {
  session.input.placeholder = `1h30m or ${view.time_example}`;
  byId("empty").hidden = view.durations.length > 0;
  list.replaceChildren(
    ...view.durations.map(({ minutes, label }, index) => {
      const row = document.createElement("li");
      const text = document.createElement("span");
      text.textContent = label;
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "✕";
      remove.setAttribute("aria-label", `Remove ${label}`);
      remove.addEventListener("click", () => removeDuration(minutes, index));
      row.append(text, remove);
      return row;
    }),
  );
}

async function removeDuration(preset, index) {
  clearError(duration);
  try {
    render(await invoke("remove_duration", { preset }));
    const buttons = list.querySelectorAll("button");
    (buttons[Math.min(index, buttons.length - 1)] ?? duration.input).focus();
  } catch (error) {
    showError(duration, error);
  }
}

byId("start-form").addEventListener("submit", async (event) => {
  event.preventDefault();
  try {
    await invoke("start_custom", { input: session.input.value });
  } catch (error) {
    showError(session, error);
  }
});

byId("add-form").addEventListener("submit", async (event) => {
  event.preventDefault();
  try {
    render(await invoke("add_duration", { input: duration.input.value }));
    duration.input.value = "";
    clearError(duration);
    duration.input.focus();
  } catch (error) {
    showError(duration, error);
  }
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") invoke("close_custom");
});

invoke("custom_view").then(render);
