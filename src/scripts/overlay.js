import { invoke, convertFileSrc } from '@tauri-apps/api/core';

let countdownInterval = null;
let slideshowInterval = null;
let mediaIndex = 0;
let mediaFiles = [];

async function init() {
    try {
        const [result, slideshowInterval, restDuration] = await Promise.all([
            invoke('get_media_files'),
            invoke('get_slideshow_interval'),
            invoke('get_rest_duration'),
        ]);

        mediaFiles = result.files;

        if (mediaFiles.length > 0) {
            const startIndex = Math.floor(Math.random() * mediaFiles.length);
            showMedia(startIndex);
            startSlideshow(slideshowInterval);
        } else {
            if (!result.exists) {
                showError('Folder not found: ' + result.folder);
            } else {
                showError('No images in: ' + result.folder + ' (' + result.count + ' files)');
            }
            const imgEl = document.getElementById('character-image');
            imgEl.style.display = 'block';
            imgEl.src = '/assets/placeholder.png';
        }

        startCountdown(restDuration);
    } catch (e) {
        console.error('init overlay error:', e);
        showError('Init fail: ' + (e.message || e));
        document.getElementById('character-image').style.display = 'block';
        document.getElementById('character-image').src = '/assets/placeholder.png';
        startCountdown(300);
    }

    document.addEventListener('contextmenu', (e) => e.preventDefault());
    document.addEventListener('keydown', handleKeydown);
    document.getElementById('password-input').focus();
    document.getElementById('submit-btn').addEventListener('click', checkPassword);
}

function showMedia(index) {
    if (index >= mediaFiles.length) return;
    const path = mediaFiles[index];
    const isVideo = /\.(webm|mp4)$/i.test(path);
    const videoEl = document.getElementById('character-video');
    const imgEl = document.getElementById('character-image');

    const assetUrl = convertFileSrc(path);
    console.log('media:', path, '->', assetUrl);

    if (isVideo) {
        imgEl.style.display = 'none';
        videoEl.style.display = 'block';
        videoEl.querySelector('source').src = assetUrl;
        videoEl.load();
        videoEl.play().catch(() => {});
    } else {
        videoEl.style.display = 'none';
        videoEl.pause();
        imgEl.style.display = 'block';
        imgEl.onerror = () => {
            console.error('Failed to load image:', assetUrl);
            showError('Img fail: ' + path.split('\\').pop());
        };
        imgEl.src = assetUrl;
    }
    mediaIndex = index;
}

function startSlideshow(interval) {
    if (slideshowInterval) clearInterval(slideshowInterval);
    if (mediaFiles.length <= 1) return;
    slideshowInterval = setInterval(() => {
        const next = (mediaIndex + 1) % mediaFiles.length;
        showMedia(next);
    }, interval * 1000);
}

function startCountdown(seconds) {
    let remaining = seconds;
    const display = document.getElementById('countdown-display');
    display.style.display = 'block';

    const update = () => {
        const min = Math.floor(remaining / 60);
        const sec = remaining % 60;
        display.textContent = `${min}:${sec.toString().padStart(2, '0')}`;
        if (remaining <= 0) {
            clearInterval(countdownInterval);
            doDismiss();
        }
        remaining--;
    };
    update();
    countdownInterval = setInterval(update, 1000);
}

function handleKeydown(e) {
    if (e.key === 'Enter') {
        e.preventDefault();
        checkPassword();
    }
}

function showError(msg) {
    const el = document.getElementById('error-msg');
    el.textContent = msg;
    el.style.display = 'block';
}

async function checkPassword() {
    const input = document.getElementById('password-input');
    try {
        const ok = await invoke('check_password', { password: input.value });
        if (ok) {
            await doDismiss();
        } else {
            input.value = '';
            input.classList.add('shake');
            showError('Wrong password!');
            setTimeout(() => {
                input.classList.remove('shake');
                document.getElementById('error-msg').style.display = 'none';
            }, 500);
        }
    } catch (e) {
        console.error('check password error:', e);
        showError('Error: ' + e.message);
    }
}

async function doDismiss() {
    if (countdownInterval) clearInterval(countdownInterval);
    if (slideshowInterval) clearInterval(slideshowInterval);
    try {
        await invoke('dismiss');
    } catch (e) {
        console.error('dismiss error:', e);
        showError('Dismiss error: ' + e.message);
    }
}

document.addEventListener('DOMContentLoaded', init);
