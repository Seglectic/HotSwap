// Colour themes. Each sets the UI's CSS variables; the 3D scene derives its colours from them.
// Palettes follow each theme's published colours.

export const THEMES = [
  { id: 'hotswap', name: 'Hot Swap', scheme: 'dark',
    bg: '#121418', panel: '#1a1d23', panel2: '#20242c', ink: '#d9dee7', dim: '#7c8493', line: '#2b3039',
    accent: '#6fd3c4', ok: '#82c28d', warn: '#e0a45a', bad: '#e06a5a', ext: '#c7a0f0' },
  { id: 'tokyo-night', name: 'Tokyo Night', scheme: 'dark',
    bg: '#1a1b26', panel: '#16161e', panel2: '#24283b', ink: '#c0caf5', dim: '#565f89', line: '#292e42',
    accent: '#7aa2f7', ok: '#9ece6a', warn: '#e0af68', bad: '#f7768e', ext: '#bb9af7' },
  { id: 'tokyo-night-storm', name: 'Tokyo Night Storm', scheme: 'dark',
    bg: '#24283b', panel: '#1f2335', panel2: '#292e42', ink: '#c0caf5', dim: '#737aa2', line: '#3b4261',
    accent: '#7dcfff', ok: '#9ece6a', warn: '#e0af68', bad: '#f7768e', ext: '#bb9af7' },
  { id: 'catppuccin-mocha', name: 'Catppuccin Mocha', scheme: 'dark',
    bg: '#1e1e2e', panel: '#181825', panel2: '#313244', ink: '#cdd6f4', dim: '#7f849c', line: '#45475a',
    accent: '#cba6f7', ok: '#a6e3a1', warn: '#fab387', bad: '#f38ba8', ext: '#f5c2e7' },
  { id: 'catppuccin-macchiato', name: 'Catppuccin Macchiato', scheme: 'dark',
    bg: '#24273a', panel: '#1e2030', panel2: '#363a4f', ink: '#cad3f5', dim: '#8087a2', line: '#494d64',
    accent: '#8aadf4', ok: '#a6da95', warn: '#f5a97f', bad: '#ed8796', ext: '#c6a0f6' },
  { id: 'catppuccin-latte', name: 'Catppuccin Latte', scheme: 'light',
    bg: '#eff1f5', panel: '#e6e9ef', panel2: '#dce0e8', ink: '#4c4f69', dim: '#8c8fa1', line: '#ccd0da',
    accent: '#8839ef', ok: '#40a02b', warn: '#df8e1d', bad: '#d20f39', ext: '#ea76cb' },
  { id: 'dracula', name: 'Dracula', scheme: 'dark',
    bg: '#282a36', panel: '#21222c', panel2: '#343746', ink: '#f8f8f2', dim: '#6272a4', line: '#44475a',
    accent: '#bd93f9', ok: '#50fa7b', warn: '#ffb86c', bad: '#ff5555', ext: '#ff79c6' },
  { id: 'nord', name: 'Nord', scheme: 'dark',
    bg: '#2e3440', panel: '#3b4252', panel2: '#434c5e', ink: '#eceff4', dim: '#8f9bb3', line: '#4c566a',
    accent: '#88c0d0', ok: '#a3be8c', warn: '#ebcb8b', bad: '#bf616a', ext: '#b48ead' },
  { id: 'gruvbox-dark', name: 'Gruvbox Dark', scheme: 'dark',
    bg: '#282828', panel: '#1d2021', panel2: '#3c3836', ink: '#ebdbb2', dim: '#928374', line: '#504945',
    accent: '#8ec07c', ok: '#b8bb26', warn: '#fabd2f', bad: '#fb4934', ext: '#d3869b' },
  { id: 'gruvbox-light', name: 'Gruvbox Light', scheme: 'light',
    bg: '#fbf1c7', panel: '#f2e5bc', panel2: '#ebdbb2', ink: '#3c3836', dim: '#7c6f64', line: '#d5c4a1',
    accent: '#427b58', ok: '#79740e', warn: '#b57614', bad: '#9d0006', ext: '#8f3f71' },
  { id: 'one-dark', name: 'One Dark', scheme: 'dark',
    bg: '#282c34', panel: '#21252b', panel2: '#2c313a', ink: '#abb2bf', dim: '#5c6370', line: '#3e4451',
    accent: '#61afef', ok: '#98c379', warn: '#e5c07b', bad: '#e06c75', ext: '#c678dd' },
  { id: 'solarized-dark', name: 'Solarized Dark', scheme: 'dark',
    bg: '#002b36', panel: '#073642', panel2: '#0b3f4c', ink: '#93a1a1', dim: '#657b83', line: '#1c4f5a',
    accent: '#2aa198', ok: '#859900', warn: '#b58900', bad: '#dc322f', ext: '#6c71c4' },
  { id: 'solarized-light', name: 'Solarized Light', scheme: 'light',
    bg: '#fdf6e3', panel: '#eee8d5', panel2: '#e6dfca', ink: '#586e75', dim: '#93a1a1', line: '#d9d2bd',
    accent: '#268bd2', ok: '#859900', warn: '#b58900', bad: '#dc322f', ext: '#6c71c4' },
  { id: 'rose-pine', name: 'Rosé Pine', scheme: 'dark',
    bg: '#191724', panel: '#1f1d2e', panel2: '#26233a', ink: '#e0def4', dim: '#6e6a86', line: '#403d52',
    accent: '#ebbcba', ok: '#9ccfd8', warn: '#f6c177', bad: '#eb6f92', ext: '#c4a7e7' },
  { id: 'rose-pine-dawn', name: 'Rosé Pine Dawn', scheme: 'light',
    bg: '#faf4ed', panel: '#fffaf3', panel2: '#f2e9e1', ink: '#575279', dim: '#9893a5', line: '#dfdad9',
    accent: '#d7827e', ok: '#56949f', warn: '#ea9d34', bad: '#b4637a', ext: '#907aa9' },
  { id: 'everforest', name: 'Everforest', scheme: 'dark',
    bg: '#2d353b', panel: '#272e33', panel2: '#343f44', ink: '#d3c6aa', dim: '#859289', line: '#475258',
    accent: '#a7c080', ok: '#83c092', warn: '#dbbc7f', bad: '#e67e80', ext: '#d699b6' },
  { id: 'kanagawa', name: 'Kanagawa', scheme: 'dark',
    bg: '#1f1f28', panel: '#16161d', panel2: '#2a2a37', ink: '#dcd7ba', dim: '#727169', line: '#363646',
    accent: '#7e9cd8', ok: '#98bb6c', warn: '#e6c384', bad: '#e46876', ext: '#957fb8' },
  { id: 'monokai', name: 'Monokai', scheme: 'dark',
    bg: '#272822', panel: '#1e1f1c', panel2: '#3e3d32', ink: '#f8f8f2', dim: '#75715e', line: '#49483e',
    accent: '#a6e22e', ok: '#a6e22e', warn: '#e6db74', bad: '#f92672', ext: '#ae81ff' },
  { id: 'github-dark', name: 'GitHub Dark', scheme: 'dark',
    bg: '#0d1117', panel: '#161b22', panel2: '#21262d', ink: '#c9d1d9', dim: '#8b949e', line: '#30363d',
    accent: '#58a6ff', ok: '#3fb950', warn: '#d29922', bad: '#f85149', ext: '#bc8cff' },
];

export const themeById = (id) => THEMES.find((t) => t.id === id) ?? THEMES[0];

/** Mix two #rrggbb colours: t = 0 → a, 1 → b. */
export function mix(a, b, t) {
  const p = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
  const [x, y] = [p(a), p(b)];
  return '#' + x.map((v, i) => Math.round(v + (y[i] - v) * t).toString(16).padStart(2, '0')).join('');
}

/** Apply a theme to the document; returns the colours the 3D scene should use. */
export function applyTheme(theme) {
  const root = document.documentElement.style;
  for (const k of ['bg', 'panel', 'panel2', 'ink', 'dim', 'line', 'accent', 'ok', 'warn', 'bad', 'ext']) root.setProperty(`--${k}`, theme[k]);
  root.setProperty('color-scheme', theme.scheme); // native controls (dropdown lists, scrollbars) follow
  document.documentElement.dataset.scheme = theme.scheme;
  const light = theme.scheme === 'light';
  return {
    background: theme.bg,
    table: mix(theme.bg, theme.panel2, light ? 0.6 : 0.45),
    grid: mix(theme.bg, theme.line, light ? 0.55 : 0.5),
    grid2: mix(theme.bg, theme.line, light ? 0.3 : 0.25),
    accent: theme.accent,
    ok: theme.ok,
    warn: theme.warn,
    dim: theme.dim,
    light,
  };
}
