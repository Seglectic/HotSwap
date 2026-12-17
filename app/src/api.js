// The only module that knows how the front end talks to the core. Today that's Tauri's
// invoke; a VR or browser client can swap in an HTTP transport with the same calls.
import { invoke, Channel } from '@tauri-apps/api/core';

export const api = {
  board: () => invoke('get_board'),
  detail: (id) => invoke('project_detail', { id }),
  setNextStep: (id, text) => invoke('set_next_step', { id, text }),
  setHidden: (id, hidden) => invoke('set_hidden', { id, hidden }),
  createProject: (req) => invoke('create_project', { req }),
  /** `action`: promote · demote · rename (with `name`). Agents working there are told the new path. */
  moveProject: (id, action, name = null) => invoke('move_project', { id, action, name }),
  setColor: (ids, color) => invoke('set_color', { ids, color }),
  openFolder: (id) => invoke('open_folder', { id }),
  setExternal: (id, external) => invoke('set_external', { id, external }),
  saveLayout: (positions) => invoke('save_layout', { positions }),
  getConsole: () => invoke('get_console'),
  setConsole: (console) => invoke('set_console', { console }),
  setItemStatus: (change) => invoke('set_item_status', { change }),
  addItem: (card) => invoke('add_item', { card }),
  moveItem: (change) => invoke('move_item', { change }),
  removeItem: (change) => invoke('remove_item', { change }),
  startSide: (req) => invoke('start_side', { req }),
  setItemTitle: (change) => invoke('set_item_title', { change }),
  reviewItem: (r) => invoke('review_item', { r }),
  setActivePhase: (change) => invoke('set_active_phase', { change }),
  editPhase: (action, change) => invoke('edit_phase', { action, change }),
  /** A terminal on an agent's tmux window (D38). `onEvent` gets output as a Uint8Array, or `{ end: true }`. */
  termOpen: (pane, cols, rows, onEvent) => {
    const ch = new Channel();
    ch.onmessage = (m) => onEvent(m instanceof ArrayBuffer ? new Uint8Array(m) : Array.isArray(m) ? new Uint8Array(m) : m);
    return invoke('term_open', { pane, cols, rows, onData: ch });
  },
  /** A tmux shell at the project (F5), for the Terminal tab when no agent runs there. */
  shellPane: (id) => invoke('shell_pane', { id }),
  /** Move an agent's pane from Hot Swap's tmux session to yours, still running (F5). */
  adoptPane: (pane, id) => invoke('adopt_pane', { pane, id }),
  /** Raw image bytes (a Blob's ArrayBuffer) → a temp file path the agent can read. */
  savePastedImage: (bytes, ext) => invoke('save_pasted_image', new Uint8Array(bytes), { headers: { 'x-ext': ext } }),
  termWrite: (id, data) => invoke('term_write', { id, data }),
  termResize: (id, cols, rows) => invoke('term_resize', { id, cols, rows }),
  termClose: (id) => invoke('term_close', { id }),
  reorderItem: (change) => invoke('reorder_item', { change }),
  getSettings: () => invoke('get_settings'),
  setSettings: (settings) => invoke('set_settings', { settings }),
  sessions: () => invoke('get_sessions'),
  usage: () => invoke('get_usage'),
  sendMessage: (sessionId, text, agent = null) => invoke('send_message', { sessionId, text, agent }),
  integrationsStatus: () => invoke('integrations_status'),
  installStatusline: () => invoke('install_statusline'),
  installHook: () => invoke('install_hook'),
  inboxHookInstalled: () => invoke('inbox_hook_installed'),
  startRun: (agent, mode, existing = null, pane = null, model = null) => invoke('start_run', { req: { agent, mode, existing, pane, model } }),
  review: () => invoke('get_review'),
  /** A Review card's run as it was at its handoff (F7), or null. */
  itemReview: (projectId, item) => invoke('item_review', { projectId, item }),
  base: (id) => invoke('get_base', { id }),
  squad: (id) => invoke('get_squad', { id }),
  squadSay: (id, text, sessionId = null) => invoke('squad_say', { id, text, sessionId }),
  squadDecide: (d) => invoke('squad_decide', { d }),
  skillStatus: () => invoke('skill_status'),
  checkDeps: () => invoke('check_deps'),
  agentModels: () => invoke('agent_models'),
  installSkill: () => invoke('install_skill'),
  decideRun: (d) => invoke('decide_run', { d }),
  undoAccept: () => invoke('undo_accept'),
  questions: () => invoke('get_questions'),
  answerQuestion: (id, text) => invoke('answer_question', { id, text }),
  focusPane: (pane) => invoke('focus_pane', { pane }),
  addHistory: (entry) => invoke('add_history', { entry }),
};
