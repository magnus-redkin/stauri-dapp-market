import { mount } from 'svelte';
import App from './App.svelte';
import { initTheme } from './theme.js';
import { initShortcuts } from './shortcuts.js';
import './app.css';

// Both listeners start before the first render: the host may have sent the
// theme already, and Ctrl+Q pressed over this frame never reaches Stauri
// otherwise.
initTheme();
initShortcuts();

mount(App, { target: document.getElementById('app') });
