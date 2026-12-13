(() => {
  const id = document.currentScript.dataset.selection;
  window.addEventListener("load", async () => {
    await document.fonts.ready;
    requestAnimationFrame(() => {
      const block = document.querySelector('[data-odoc="' + id + '"]');
      block?.scrollIntoView({block: "center"});
    });
  }, {once: true});
})();
