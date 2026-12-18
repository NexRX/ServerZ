customElements.define(
  "serverz-input-list",
  class extends HTMLElement {
    connectedCallback() {
      const find = (key) => this.querySelector(`[data-list-${key}]`);
      const action = (root, key) =>
        root.querySelector(`[data-list-action="${key}"]`);
      const draft = find("draft");
      const payload = find("value");
      const rows = find("items");
      const template = find("row-template");
      const empty = find("empty");
      const error = find("error");
      const label = find("label");
      const save = action(this, "save");
      const cancel = action(this, "cancel");
      const initial = payload.value;
      let items = JSON.parse(initial);
      const min = Number(this.dataset.minItems);
      const max = Number(this.dataset.maxItems ?? Infinity);
      const unique = this.hasAttribute("data-unique");
      const listeners = new AbortController();
      this.listeners = listeners;
      const on = (el, event, fn) =>
        el.addEventListener(event, fn, { signal: listeners.signal });
      let editing = null;
      const clearDraft = () => {
        editing = null;
        draft.value = "";
      };
      clearDraft();
      const emptyDraft = draft.value;
      const isPending = () =>
        editing !== null ||
        draft.value !== emptyDraft ||
        draft.validity.badInput;

      function itemError() {
        if (!draft.validity.valid) return draft.validationMessage;
        if (!draft.value.trim()) return "Enter a value.";
        // Browsers skip length checks on programmatically assigned values (e.g. on Edit).
        if (draft.minLength >= 0 && draft.value.length < draft.minLength) {
          return `Enter at least ${draft.minLength} characters.`;
        }
        if (draft.maxLength >= 0 && draft.value.length > draft.maxLength) {
          return `Enter no more than ${draft.maxLength} characters.`;
        }
        if (editing === null && items.length >= max)
          return `Use no more than ${max} items.`;
        if (
          unique &&
          items.some((item, index) => index !== editing && item === draft.value)
        ) {
          return "This item is already in the list.";
        }
        return "";
      }

      function listError() {
        if (items.length < min)
          return `Add at least ${min} ${min === 1 ? "item" : "items"}.`;
        if (items.length > max) return `Use no more than ${max} items.`;
        if (unique && new Set(items).size !== items.length)
          return "Remove or edit duplicate items.";
        return "";
      }

      function showError(message) {
        if (error.textContent !== message) error.textContent = message;
        draft.setAttribute("aria-invalid", String(Boolean(message)));
      }

      function refresh(draftError = "") {
        const pending = isPending();
        const listMessage = listError();
        // Keep the unnamed editor eligible for native form validation. This
        // also works with Datastar's form actions, which call checkValidity().
        draft.setCustomValidity(
          pending
            ? draftError || "Save or cancel the current item before submitting."
            : listMessage,
        );
        showError(draftError || listMessage);
        label.textContent =
          editing === null ? "New item" : `Edit item ${editing + 1}`;
        save.textContent = editing === null ? "Add" : "Save edit";
        cancel.hidden = !pending;
        Array.from(rows.children).forEach((row, index) => {
          action(row, "up").disabled = pending || index === 0;
          action(row, "down").disabled = pending || index === items.length - 1;
          action(row, "edit").disabled = pending;
          action(row, "delete").disabled = pending;
        });
      }

      function renderList() {
        rows.replaceChildren(
          ...items.map((item) => {
            const row = template.content.cloneNode(true);
            row.querySelector("[data-list-text]").textContent =
              draft.type === "password" ? "••••••••" : item;
            return row;
          }),
        );
        empty.hidden = items.length > 0;
        payload.value = JSON.stringify(items);
        refresh();
      }

      function saveItem() {
        draft.setCustomValidity("");
        const message = itemError();
        if (message) {
          refresh(message);

          draft.focus();
          return;
        }
        const index = editing;
        if (index === null) items.push(draft.value);
        else items[index] = draft.value;
        clearDraft();
        renderList();
        if (index === null) draft.focus();
        else action(rows.children[index], "edit").focus();
      }

      draft.disabled = false;
      save.disabled = false;
      renderList();

      on(draft, "input", () => {
        draft.setCustomValidity("");
        refresh(isPending() ? itemError() : "");
      });
      on(draft, "invalid", () => showError(draft.validationMessage));
      on(draft, "keydown", (event) => {
        if (
          event.key === "Enter" &&
          !event.isComposing &&
          draft.tagName !== "TEXTAREA"
        ) {
          event.preventDefault();
          saveItem();
        }
      });
      on(this, "click", (event) => {
        const button = event.target.closest("button[data-list-action]");
        if (!button || button.closest("serverz-input-list") !== this) return;
        const key = button.dataset.listAction;
        if (key === "save") return saveItem();
        if (key === "cancel") {
          const index = editing;
          clearDraft();
          refresh();
          if (index === null) draft.focus();
          else action(rows.children[index], "edit").focus();
          return;
        }
        const index = Array.prototype.indexOf.call(
          rows.children,
          button.closest("li"),
        );
        if (index < 0 || isPending()) return;
        if (key === "edit") {
          editing = index;
          draft.value = items[index];
          draft.setCustomValidity("");
          refresh(itemError());
          draft.focus();
        } else if (key === "delete") {
          items.splice(index, 1);
          renderList();
          const next = rows.children[Math.min(index, items.length - 1)];
          (next ? action(next, "delete") : draft).focus();
        } else {
          const next = index + (key === "up" ? -1 : 1);
          if (next < 0 || next >= items.length) return;
          [items[index], items[next]] = [items[next], items[index]];
          renderList();
          const moved = rows.children[next];
          const sameAction = action(moved, key);
          (sameAction.disabled
            ? action(moved, key === "up" ? "down" : "up")
            : sameAction
          ).focus();
        }
      });
      if (draft.form) {
        on(draft.form, "reset", (event) => {
          // Wait for the browser to reset the native controls first.
          setTimeout(() => {
            if (event.defaultPrevented || listeners.signal.aborted) return;
            items = JSON.parse(initial);
            clearDraft();
            renderList();
          });
        });
      }
    }

    disconnectedCallback() {
      this.listeners?.abort();
    }
  },
);
