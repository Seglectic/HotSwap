// Markdown for agent replies: the subset agents actually write (headings, lists with nesting
// and task boxes, fenced code, inline code, bold, italics, strikethrough, quotes, rules, pipe
// tables, links). Everything is HTML-escaped first, so agent text can't inject markup. Links
// render as text with the URL on hover: following one would navigate the app's own webview.
// Pure and DOM-free, so other clients (VR) can reuse it.

const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

const FENCE = /^\s*(```+|~~~+)\s*([\w+#.-]*)\s*$/;
const HEADING = /^\s{0,3}(#{1,6})\s+(.*?)\s*#*\s*$/;
const RULE = /^\s{0,3}([-*_])(\s*\1){2,}\s*$/;
const QUOTE = /^\s{0,3}>\s?/;
const LIST = /^(\s*)([-*+]|\d{1,9}[.)])\s+(.*)$/;
const TABLE_SEP = /^\s*\|?\s*:?-{2,}:?\s*(\|\s*:?-{2,}:?\s*)*\|?\s*$/;

/** Inline spans of one line (already a single block's text). */
export function inline(s) {
  // Code spans first: their contents are literal.
  return String(s).split(/(`+[^`]*?`+)/).map((part, i) => {
    if (i % 2) return `<code>${esc(part.replace(/^`+|`+$/g, ''))}</code>`;
    return esc(part)
      .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, t, u) => `<span class="md-link" title="${u}">${t}</span>`)
      .replace(/\*\*([^*]+?)\*\*|__([^_]+?)__/g, (_, a, b) => `<b>${a ?? b}</b>`)
      .replace(/(^|[^\w*])\*(?!\s)([^*]+?)\*(?!\w)/g, '$1<i>$2</i>')
      .replace(/(^|[^\w])_(?!\s)([^_]+?)_(?!\w)/g, '$1<i>$2</i>')
      .replace(/~~([^~]+?)~~/g, '<s>$1</s>');
  }).join('');
}

const indentOf = (l) => l.match(/^\s*/)[0].replace(/\t/g, '    ').length;
const isBlockStart = (l) => FENCE.test(l) || HEADING.test(l) || RULE.test(l) || QUOTE.test(l) || LIST.test(l);

function cells(row) {
  return row.trim().replace(/^\||\|$/g, '').split(/(?<!\\)\|/).map((c) => c.trim());
}

/** A list starting at lines[i]; nested lists by indent. Returns [html, next index]. */
function list(lines, i) {
  const first = LIST.exec(lines[i]);
  const base = indentOf(first[1]);
  const ordered = /\d/.test(first[2]);
  const start = ordered ? parseInt(first[2], 10) : 1;
  let html = ordered ? `<ol${start !== 1 ? ` start="${start}"` : ''}>` : '<ul>';
  let item = null; // the open <li>'s inner html
  const close = () => { if (item !== null) html += `<li>${item}</li>`; item = null; };
  while (i < lines.length) {
    const line = lines[i];
    const m = LIST.exec(line);
    if (m && indentOf(m[1]) > base && item !== null) {
      const [sub, next] = list(lines, i);
      item += sub;
      i = next;
      continue;
    }
    if (m && indentOf(m[1]) === base && /\d/.test(m[2]) === ordered) {
      close();
      const task = m[3].match(/^\[([ xX])\]\s+(.*)$/);
      item = task ? `<span class="md-task">${task[1] === ' ' ? '☐' : '☑'}</span> ${inline(task[2])}` : inline(m[3]);
      i++;
      continue;
    }
    if (!line.trim()) {
      // A blank line inside a list: keep going if the list continues after it.
      let j = i + 1;
      while (j < lines.length && !lines[j].trim()) j++;
      const n = LIST.exec(lines[j] ?? '');
      if (n && indentOf(n[1]) >= base && (indentOf(n[1]) > base || /\d/.test(n[2]) === ordered)) { i = j; continue; }
      break;
    }
    if (!m && item !== null && indentOf(line) > base && !isBlockStart(line.trim())) {
      item += `<br>${inline(line.trim())}`; // a wrapped or continued item
      i++;
      continue;
    }
    break;
  }
  close();
  return [html + (ordered ? '</ol>' : '</ul>'), i];
}

/** Render a whole message. */
export function renderMarkdown(src) {
  const lines = String(src ?? '').replace(/\r\n?/g, '\n').split('\n');
  const out = [];
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim()) { i++; continue; }

    const fence = FENCE.exec(line);
    if (fence) {
      const body = [];
      i++;
      while (i < lines.length && !lines[i].trim().startsWith(fence[1])) body.push(lines[i++]);
      i++; // the closing fence (or the end)
      out.push(`<pre class="md-code"${fence[2] ? ` data-lang="${esc(fence[2])}"` : ''}><code>${esc(body.join('\n'))}</code></pre>`);
      continue;
    }
    const h = HEADING.exec(line);
    if (h) { out.push(`<div class="md-h md-h${h[1].length}">${inline(h[2])}</div>`); i++; continue; }
    if (RULE.test(line)) { out.push('<hr>'); i++; continue; }
    if (QUOTE.test(line)) {
      const body = [];
      while (i < lines.length && QUOTE.test(lines[i])) body.push(lines[i++].replace(QUOTE, ''));
      out.push(`<blockquote>${renderMarkdown(body.join('\n'))}</blockquote>`);
      continue;
    }
    if (line.includes('|') && TABLE_SEP.test(lines[i + 1] ?? '')) {
      const head = cells(line);
      const align = cells(lines[i + 1]).map((c) => (c.endsWith(':') ? (c.startsWith(':') ? 'center' : 'right') : ''));
      i += 2;
      const rows = [];
      while (i < lines.length && lines[i].includes('|') && lines[i].trim()) rows.push(cells(lines[i++]));
      const td = (tag, c, k) => `<${tag}${align[k] ? ` style="text-align:${align[k]}"` : ''}>${inline(c)}</${tag}>`;
      out.push(`<div class="md-table"><table><thead><tr>${head.map((c, k) => td('th', c, k)).join('')}</tr></thead><tbody>${rows.map((r) => `<tr>${head.map((_, k) => td('td', r[k] ?? '', k)).join('')}</tr>`).join('')}</tbody></table></div>`);
      continue;
    }
    if (LIST.test(line)) {
      const [html, next] = list(lines, i);
      out.push(html);
      i = next;
      continue;
    }
    // A paragraph: up to a blank line or the next block. Single newlines stay line breaks,
    // as agents mean them in chat.
    const para = [];
    while (i < lines.length && lines[i].trim() && !(para.length && isBlockStart(lines[i])) && !(lines[i].includes('|') && TABLE_SEP.test(lines[i + 1] ?? ''))) para.push(lines[i++].trim());
    out.push(`<p>${para.map(inline).join('<br>')}</p>`);
  }
  return out.join('');
}
