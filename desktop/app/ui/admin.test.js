const assert = require("node:assert/strict");
const { test } = require("node:test");
const { adminError, adminNeedsCode, sixDigits } = require("./admin.js");

test("pede código só sem autorização valendo", () => {
  assert.equal(adminNeedsCode({ configured: true, until: null }, 100), true);
  assert.equal(adminNeedsCode({ configured: true, until: 99 }, 100), true);
  assert.equal(adminNeedsCode({ configured: true, until: 160 }, 100), false);
  assert.equal(adminNeedsCode(undefined, 100), true);
});

test("texto de cada erro do código", () => {
  assert.match(adminError("CODE_REUSED"), /próximo/);
  assert.match(adminError("CODE_BLOCKED"), /Bloqueado/);
  assert.match(adminError("TOTP_NOT_SET"), /Configurações/);
  assert.match(adminError("CODE_INVALID"), /inválido/);
  assert.equal(adminError("Digite os 6 dígitos."), "Digite os 6 dígitos.");
  assert.match(adminError("XYZ"), /Algo deu errado/);
});

test("aceita só 6 dígitos", () => {
  assert.equal(sixDigits("123456"), true);
  assert.equal(sixDigits("12345"), false);
  assert.equal(sixDigits("12a456"), false);
});
