// Dialogs and notices drawn in the page (SweetAlert2) in BetterRW's colours: "are you sure?" questions, in place of
// the browser's own box (light, and titled with the page's address), and short notices in the corner.
import Swal from 'sweetalert2';
import 'sweetalert2/dist/sweetalert2.css';
import { colors, hairline } from '../theme.js';

// SweetAlert2 reads its look from CSS variables; these win over its own defaults.
const LOOK = {
  '--swal2-background': colors.raised,
  '--swal2-color': colors.text,
  '--swal2-border': hairline,
  '--swal2-border-radius': '12px',
  '--swal2-width': '26em',
  '--swal2-backdrop': 'rgba(0, 0, 0, 0.6)',
  '--swal2-outline': `0 0 0 2px ${colors.accent}`,
  '--swal2-confirm-button-border-radius': '8px',
  '--swal2-cancel-button-border-radius': '8px',
  '--swal2-cancel-button-background-color': colors.selected,
  '--swal2-cancel-button-color': colors.text,
  '--swal2-toast-border': hairline,
  '--swal2-toast-box-shadow': '0 8px 24px rgba(0, 0, 0, 0.45)',
  '--swal2-timer-progress-bar-background': colors.accent,
};
for (const [name, value] of Object.entries(LOOK)) document.documentElement.style.setProperty(name, value);

// Asks `title`, with `text` under it. `danger` makes the confirm button red for things that can't be undone.
// Resolves to whether the user confirmed.
export async function confirm({ title, text, confirmText = 'OK', danger = false }) {
  const result = await Swal.fire({
    title,
    text,
    icon: 'warning',
    iconColor: colors.warn,
    showCancelButton: true,
    confirmButtonText: confirmText,
    cancelButtonText: 'Cancel',
    confirmButtonColor: danger ? colors.hot : colors.accent,
    reverseButtons: true, // Cancel first, the action last
    focusCancel: danger,
    heightAuto: false, // leaves the page's own height alone
    didRender: (popup) => {
      popup.querySelector('.swal2-title').style.fontSize = '1.15rem';
      popup.querySelector('.swal2-html-container').style.color = colors.muted;
      popup.querySelector('.swal2-confirm').style.color = danger ? '#fff' : colors.bg;
    },
  });
  return result.isConfirmed;
}

// A notice in the bottom-right corner that closes itself after `seconds`; the bar along its bottom counts down.
// Hovering it holds the countdown.
export function notify(text, seconds = 2) {
  Swal.fire({
    toast: true,
    position: 'bottom-end',
    title: text,
    showConfirmButton: false,
    timer: seconds * 1000,
    timerProgressBar: true,
    didOpen: (toast) => {
      toast.addEventListener('mouseenter', Swal.stopTimer);
      toast.addEventListener('mouseleave', Swal.resumeTimer);
    },
  });
}
