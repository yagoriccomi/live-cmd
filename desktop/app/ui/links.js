// Links clicáveis (F2): URL http(s), caminho Windows e caminho POSIX absoluto (033) na linha da tela.
// POSIX: "/" sem letra, "/", ":" ou "." antes (fora "//" de URL e "a/b" relativo) e com 2+ partes.
const LINK_RE = /https?:\/\/[^\s"'<>`]+|[A-Za-z]:\\[^\s"'<>|*?]*|(?<![\w/:.~-])\/[\w.~-]+\/[^\s"'<>`|]*/g;
/** Link que cobre a coluna `i` de `text`, ou null. Tira pontuação final. */
function linkAt(text, i) {
  for (const m of text.matchAll(LINK_RE)) {
    const s = m[0].replace(/[.,;:!?)\]}]+$/, "");
    if (i >= m.index && i < m.index + s.length) return s;
  }
  return null;
}
if (typeof module !== "undefined") module.exports = { linkAt };
