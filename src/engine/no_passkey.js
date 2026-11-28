// Runs before every page. Hides passkey / security-key (WebAuthn) support so
// Google sign-in offers password or phone prompts instead of a passkey.
(() => {
  const off = () =>
    Promise.reject(new DOMException('Passkeys are turned off in this app', 'NotAllowedError'));
  try {
    Object.defineProperty(window, 'PublicKeyCredential', { value: undefined, configurable: false });
  } catch (_) {}
  const c = navigator.credentials;
  if (c) {
    const get = c.get.bind(c);
    const create = c.create.bind(c);
    try {
      Object.defineProperty(c, 'get', { value: (o) => (o && o.publicKey ? off() : get(o)) });
      Object.defineProperty(c, 'create', { value: (o) => (o && o.publicKey ? off() : create(o)) });
    } catch (_) {}
  }
})();
