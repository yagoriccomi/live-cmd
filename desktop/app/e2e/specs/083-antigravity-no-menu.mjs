export default async (h) => {
  const results = await h.until(`
    if (!window.__agentMenuCheck) {
      const detect = hasAntigravity, calls = [];
      window.__agentMenuCheck = (async () => {
        try {
          const read = () => [...$("menu").querySelectorAll("[role=menuitem]")].some(b => b.textContent === "Antigravity");
          const show = (conn) => profileMenu($("local-new"), conn);
          hasAntigravity = async (conn) => { calls.push(conn); return conn === LOCAL; };
          conns["e2e-menu"] = { profiles: [] };
          // Host novo: o menu segue a lista de agentes do host, sem detectar agy.
          await show(LOCAL);
          const local = read() === conns[LOCAL].agents.some(a => a.label === "Antigravity");
          // Host antigo (sem agents): Antigravity só com agy no PATH do host.
          await show("e2e-menu");
          return { local, missing: read(), calls };
        } finally {
          hasAntigravity = detect;
          delete conns["e2e-menu"];
          closeMenu(false);
        }
      })().then(value => { window.__agentMenuResult = value; }, error => { window.__agentMenuResult = { error: String(error) }; });
    }
    return window.__agentMenuResult;
  `);
  h.eq(results, { calls: ["e2e-menu"], local: true, missing: false }, "Antigravity no menu conforme o host");
};
