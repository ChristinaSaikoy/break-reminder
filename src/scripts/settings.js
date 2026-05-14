import { invoke } from '@tauri-apps/api/core';

async function loadSettings() {
    try {
        const config = await invoke('get_config');
        document.getElementById('interval').value = config.timer_interval_minutes;
        document.getElementById('duration').value = config.rest_duration_seconds;
        document.getElementById('slideshow').value = config.slideshow_interval;
        document.getElementById('autostart').checked = config.autostart;
        document.getElementById('password').value = config.password;
        if (config.media_folder) {
            document.getElementById('media-folder').value = config.media_folder;
        }
    } catch (e) {
        console.error('load settings error:', e);
    }
}

document.getElementById('save-btn').addEventListener('click', async () => {
    const config = {
        timer_interval_minutes: parseInt(document.getElementById('interval').value),
        rest_duration_seconds: parseInt(document.getElementById('duration').value),
        password: document.getElementById('password').value || '011014',
        media_folder: document.getElementById('media-folder').value || null,
        slideshow_interval: parseInt(document.getElementById('slideshow').value),
        autostart: document.getElementById('autostart').checked,
    };

    try {
        await invoke('set_config', { config });
        await invoke('set_autostart', { enable: config.autostart });
        await invoke('close_settings');
    } catch (e) {
        console.error('save settings error:', e);
    }
});

document.addEventListener('DOMContentLoaded', loadSettings);
