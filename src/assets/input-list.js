/// <reference lib="dom" />
// @ts-check

/** @typedef {HTMLInputElement | HTMLTextAreaElement} Draft */
/** @typedef {{t: 'Vec', bits: number, v: string[]}} StringVec Topcoat's serialized Vec<String>. */

class InputList extends HTMLElement {
  /** @type {AbortController | undefined} */
  listeners;
  /** @type {MutationObserver | undefined} */
  observer;
  /** @type {string} */
  emptyDraft = "";

  static observedAttributes = ["data-validity"];

  get draft() {
    return /** @type {Draft} */ (
      this.querySelector("label input, label textarea")
    );
  }

  get save() {
    return /** @type {HTMLButtonElement} */ (
      this.querySelector('[name="save"]')
    );
  }

  get hasDraft() {
    return this.draft.value !== this.emptyDraft || this.draft.validity.badInput;
  }

  connectedCallback() {
    const draft = this.draft;
    const payload = /** @type {HTMLInputElement} */ (
      this.querySelector('input[type="hidden"]')
    );
    draft.value = "";
    this.emptyDraft = draft.value;
    draft.disabled = this.save.disabled = false;
    this.attributeChangedCallback();

    const render = () => this.renderRows(JSON.parse(payload.value));
    this.observer = new MutationObserver(render);
    this.observer.observe(payload, { attributeFilter: ["value"] });
    render();

    const { signal } = (this.listeners = new AbortController());
    draft.form?.addEventListener(
      "reset",
      (event) => {
        setTimeout(() => {
          if (event.defaultPrevented || signal.aborted) return;
          draft.value = "";
          this.dispatchEvent(new Event("listreset"));
        });
      },
      { signal },
    );
  }

  disconnectedCallback() {
    this.listeners?.abort();
    this.observer?.disconnect();
  }

  attributeChangedCallback() {
    this.draft?.setCustomValidity(this.dataset.validity ?? "");
  }

  itemError() {
    const draft = this.draft;
    draft.setCustomValidity("");
    const message = draft.validationMessage;
    this.attributeChangedCallback();
    if (message) return message;
    if (draft.minLength >= 0 && draft.value.length < draft.minLength)
      return `Enter at least ${draft.minLength} characters.`;
    if (draft.maxLength >= 0 && draft.value.length > draft.maxLength)
      return `Enter no more than ${draft.maxLength} characters.`;
    return "";
  }

  validate() {
    this.draft.dispatchEvent(new Event("input"));
  }

  /** @param {string} text */
  edit(text) {
    this.draft.value = text;
    this.validate();
    this.draft.focus();
  }

  /** @param {number} row */
  finish(row) {
    this.draft.value = "";
    this.focusAction(row, "edit");
  }

  /**
   * @param {StringVec} list
   * @param {'save' | 'delete' | 'up' | 'down' | undefined} action
   * @param {number} row One-based position, or zero for append.
   */
  change(list, action, row) {
    const items = list.v;
    const i = row - 1;
    if (action === "save") {
      items[row ? i : items.length] = this.draft.value;
    } else if (action === "delete") {
      items.splice(i, 1);
      this.focusAction(Math.min(row, items.length), action);
    } else if (action === "up" || action === "down") {
      const next = i + (action === "up" ? -1 : 1);
      if (next < 0 || next >= items.length) return list;
      [items[i], items[next]] = [items[next], items[i]];
      this.focusAction(next + 1, action);
    }
    return list;
  }

  /** @param {string[]} items */
  renderRows(items) {
    const template = /** @type {HTMLTemplateElement} */ (
      this.querySelector("template")
    );
    const rows = /** @type {HTMLOListElement} */ (this.querySelector("ol"));
    const masked = this.draft.type === "password";
    rows.replaceChildren(
      ...items.map((text, i) => {
        const row = /** @type {HTMLElement} */ (
          template.content.firstElementChild?.cloneNode(true)
        );
        const label = /** @type {HTMLElement} */ (
          row.querySelector("[data-list-text]")
        );
        label.textContent = masked ? "•".repeat(text.length) : text;
        for (const button of row.querySelectorAll("button")) {
          button.value = String(i + 1);
          button.disabled =
            (button.name === "up" && i === 0) ||
            (button.name === "down" && i === items.length - 1);
        }
        return row;
      }),
    );
  }

  /** @param {number} row @param {string} action */
  focusAction(row, action) {
    requestAnimationFrame(() => {
      const item = this.querySelectorAll("ol > li")[row - 1];
      const button =
        item?.querySelector(`button[name="${action}"]:enabled`) ??
        item?.querySelector('button:is([name="up"], [name="down"]):enabled');
      (button instanceof HTMLButtonElement ? button : this.draft).focus();
    });
  }
}

customElements.define("serverz-input-list", InputList);
