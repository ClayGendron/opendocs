(() => {
  const id = document.currentScript.dataset.selection;
  window.addEventListener("load", async () => {
    await document.fonts.ready;
    requestAnimationFrame(() => {
      const block = document.querySelector('[data-odoc="' + id + '"]');
      const slide=block?.closest("section");
      if(slide?.parentElement?.id==="odoc-content" && !slide.dataset.odocTab)slide.click();
      block?.scrollIntoView({block: "center"});
    });
  }, {once: true});
})();
