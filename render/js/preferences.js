// Remember presentation choices when storage is available. A private window,
// embedded viewer or file export can deny even the localStorage getter.
export const preferences = {
  getItem(key) { try { return localStorage.getItem(key); } catch { return null; } },
  setItem(key, value) { try { localStorage.setItem(key, value); } catch { /* session only */ } },
  removeItem(key) { try { localStorage.removeItem(key); } catch { /* session only */ } },
};
