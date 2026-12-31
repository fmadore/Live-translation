// What Linux says differently: the messages that name a Windows place (Credential Manager, the
// notification area, Windows Settings, "this PC") in words that hold on any Linux desktop (the
// system keyring, the desktop's status icons, its Sound settings, "this computer"). French and
// German name the tray after Windows' notification area, so here it is the zone d’état and the
// Statusbereich; English already says tray.
//
// Linux has no one settings app or tray to name, so these describe rather than give a path:
// GNOME, KDE Plasma and the others each call the same place something else. Keys are written
// as on Windows (Ctrl+F), so `keys` is not overridden. As for `mac.ts`, `index.ts` lays these
// over the catalog and `i18n.test.ts` checks that every path exists there with the same kind of
// value, and that the three languages override the same messages.
//
// The keyring is the Secret Service: GNOME Keyring or KWallet, which the `keyring` crate
// reaches over D-Bus. System audio is an output's monitor, recorded through PulseAudio or
// PipeWire; there is nothing to allow, so no message sends the operator to a permission. One
// application is known by what it plays, not by a window, so it is listed once it plays something.

import type { Messages } from './en';
import type { Overrides } from './mac';

export type LinuxMessages = Overrides<Messages>;

export const linuxEn: LinuxMessages = {
	usability: {
		profileHint:
			'Saves setup, appearance and overlay position on this computer, without API keys. Load while stopped; check the selected devices before starting. Applications must be selected again.',
		profileMissing:
			'An audio device is unavailable; the system default is selected. Check it before starting.'
	},
	theme: {
		note: 'System follows the light or dark style of your desktop. The caption overlay keeps its own colours.'
	},
	// Linux gives the webview no text size to multiply, so this setting is the only one.
	textSize: {
		note: 'Makes the text in this window larger or smaller. The caption overlay keeps its own size.'
	},
	applications: {
		recovery:
			'Select the application again once it is open and playing. Other system audio is never selected automatically.',
		unsupported:
			'Application capture needs a PulseAudio or PipeWire sound server, and none answers. Refresh once it is running.',
		hint: 'Captures the selected application and its helper processes, including its notifications. A browser selection may include multiple tabs. An application joins the list when it plays something: start playback, then refresh.',
		empty: 'No application is playing. Start playback in the application, then refresh.'
	},
	devices: {
		idleFallback:
			'A saved audio device is unavailable. The next session will use the system default.'
	},
	whisper: {
		graphicsNote:
			'Faster where the computer has a suitable one; otherwise, or if it fails, Whisper runs on the processor.'
	},
	window: {
		minimizeToTray: 'Minimize to tray',
		keepRunning: 'Keep running in the tray when I close this window',
		keepRunningNote:
			'Off by default, so the close button quits as usual. With it on, closing leaves the session captioning and the tray icon is how you get back.',
		needsDesktop: 'Needs the desktop app — a browser preview has no tray.'
	},
	zoom: {
		privacy: 'Sharing sends caption text to Zoom, even when captions are made on this computer.'
	},
	key: {
		saved: 'Saved in the system keyring · sent only to the provider',
		desc: {
			before: 'Stored in the system keyring and sent only to the provider. Needs access to'
		},
		removePrompt: {
			body: (name: string) =>
				`The ${name} key will be deleted from the system keyring. To use this engine again, you will have to paste the key again.`
		}
	},
	transcript: {
		recovery: {
			note: 'Writes the finalized lines to this computer every few seconds so a crash or a power cut cannot take the session. Never leaves the machine, holds no audio and no API key, and is deleted as soon as you save, clear, or switch this off.'
		}
	},
	prompt: {
		recovery: {
			body: (lines: number, savedAt: string) =>
				lines === 1
					? `The app closed with 1 unsaved line still in the log. It was spooled locally at ${savedAt} and has not left this computer.`
					: `The app closed with ${lines} unsaved lines still in the log. They were spooled locally at ${savedAt} and have not left this computer.`
		},
		activeSession: {
			noteBefore:
				'To put the window away without stopping anything, use Minimize to tray — or turn on',
			noteEmphasis: 'Keep running in the tray when I close this window'
		},
		trayHide: {
			bodyBefore:
				'You asked for closing this window to leave the app running in the tray, so it will disappear from the screen',
			bodyAfter:
				'Its icon stays where your desktop shows status icons, in the top bar or the panel — open it, show or hide the overlay, stop the session, or quit from there. On GNOME, the icon needs the AppIndicator extension.',
			noteEmphasis: 'Keep running in the tray when I close this window',
			hide: 'Got it — hide to the tray'
		}
	},
	error: {
		deviceEnumeration: 'The sound server could not list the audio devices',
		keychain:
			'The system keyring refused the request. Check that GNOME Keyring or KWallet is running and unlocked',
		openLink: 'No browser could be opened for the page',
		micStream:
			'The microphone stopped sending audio. Check the connection in your desktop’s Sound settings, then retry',
		micCapture:
			'Microphone capture failed. Check that the microphone is connected and not muted in your desktop’s Sound settings, then start again',
		micNone: 'No microphone is connected to this computer. Connect one, or choose System audio',
		systemCapture:
			'System audio capture failed. It needs a PulseAudio or PipeWire sound server; check the selected output in your desktop’s Sound settings, then retry'
	}
};

export const linuxFr: LinuxMessages = {
	usability: {
		profileHint:
			'Enregistre la configuration, l’apparence et la position sur cet ordinateur, sans clé API. Chargez à l’arrêt et vérifiez les périphériques. Sélectionnez à nouveau l’application à capturer.',
		profileMissing:
			'Un périphérique audio est absent ; celui par défaut du système est sélectionné. Vérifiez-le avant de démarrer.'
	},
	theme: {
		note: '« Système » suit le style clair ou sombre de votre bureau. La surimpression des sous-titres garde ses propres couleurs.'
	},
	textSize: {
		note: 'Agrandit ou réduit le texte de cette fenêtre. La surimpression des sous-titres garde sa propre taille.'
	},
	applications: {
		recovery:
			'Sélectionnez à nouveau l’application une fois qu’elle est ouverte et qu’elle émet du son. Les autres sons système ne sont jamais sélectionnés automatiquement.',
		unsupported:
			'La capture par application nécessite un serveur de son PulseAudio ou PipeWire, et aucun ne répond. Actualisez une fois qu’il est lancé.',
		hint: 'Capture l’application sélectionnée et ses processus auxiliaires, y compris ses notifications. Pour un navigateur, plusieurs onglets peuvent être inclus. Une application entre dans la liste quand elle émet du son : lancez la lecture, puis actualisez.',
		empty:
			'Aucune application n’émet de son. Lancez la lecture dans l’application, puis actualisez.'
	},
	devices: {
		idleFallback:
			'Un appareil audio mémorisé est indisponible. La prochaine session utilisera le choix par défaut du système.'
	},
	whisper: {
		graphicsNote:
			'Plus rapide si l’ordinateur en a un qui convient\u00a0; sinon, ou en cas d’échec, Whisper fonctionne sur le processeur.'
	},
	window: {
		minimizeToTray: 'Réduire dans la zone d’état',
		keepRunning: 'Garder l’application active dans la zone d’état quand je ferme cette fenêtre',
		keepRunningNote:
			'Désactivé par défaut : le bouton de fermeture quitte l’application comme d’habitude. Activé, fermer la fenêtre laisse la session sous-titrer, et l’icône de la zone d’état est le moyen d’y revenir.',
		needsDesktop:
			'Nécessite l’application de bureau — un aperçu dans un navigateur n’a pas d’icône d’état.'
	},
	zoom: {
		privacy:
			'Le partage envoie le texte des sous-titres à Zoom, même quand ils sont produits sur cet ordinateur.'
	},
	key: {
		saved: 'Enregistrée dans le trousseau du système · transmise uniquement au fournisseur',
		desc: {
			before:
				'Enregistrée dans le trousseau du système et transmise uniquement au fournisseur. Nécessite l’accès à'
		},
		removePrompt: {
			body: (name: string) =>
				`La clé ${name} sera supprimée du trousseau du système. Pour utiliser de nouveau ce moteur, il faudra la coller à nouveau.`
		}
	},
	transcript: {
		recovery: {
			note: 'Écrit les lignes finalisées sur cet ordinateur toutes les quelques secondes, afin qu’un plantage ou une coupure de courant n’emporte pas la session. Ne quitte jamais la machine, ne contient ni audio ni clé API, et est supprimée dès que vous enregistrez, effacez ou désactivez cette option.'
		}
	},
	prompt: {
		recovery: {
			body: (lines: number, savedAt: string) =>
				lines === 1
					? `L’application s’est fermée alors que ${lines} ligne non enregistrée était encore dans le journal. Elle a été copiée localement à ${savedAt} et n’a pas quitté cet ordinateur.`
					: `L’application s’est fermée alors que ${lines} lignes non enregistrées étaient encore dans le journal. Elles ont été copiées localement à ${savedAt} et n’ont pas quitté cet ordinateur.`
		},
		activeSession: {
			noteBefore:
				'Pour ranger la fenêtre sans rien arrêter, utilisez Réduire dans la zone d’état — ou activez',
			noteEmphasis: 'Garder l’application active dans la zone d’état quand je ferme cette fenêtre'
		},
		trayHide: {
			bodyBefore:
				'Vous avez demandé que la fermeture de cette fenêtre laisse l’application active dans la zone d’état : elle va donc disparaître de l’écran',
			bodyAfter:
				'Son icône reste là où votre bureau affiche les icônes d’état, dans la barre supérieure ou le tableau de bord — vous pouvez y ouvrir l’application, afficher ou masquer la surimpression, arrêter la session ou quitter. Sous GNOME, l’icône nécessite l’extension AppIndicator.',
			noteEmphasis: 'Garder l’application active dans la zone d’état quand je ferme cette fenêtre',
			hide: 'Compris — réduire dans la zone d’état'
		}
	},
	error: {
		deviceEnumeration: 'Le serveur de son n’a pas pu énumérer les appareils audio',
		keychain:
			'Le trousseau du système a refusé la demande. Vérifiez que GNOME Keyring ou KWallet est lancé et déverrouillé',
		openLink: 'Aucun navigateur n’a pu ouvrir la page',
		micStream:
			'Le microphone a cessé d’envoyer de l’audio. Vérifiez la connexion dans les réglages Son de votre bureau, puis réessayez',
		micCapture:
			'La capture du microphone a échoué. Vérifiez que le microphone est branché et n’est pas coupé dans les réglages Son de votre bureau, puis redémarrez',
		micNone:
			'Aucun microphone n’est connecté à cet ordinateur. Branchez-en un ou choisissez Audio système',
		systemCapture:
			'La capture de l’audio système a échoué. Elle nécessite un serveur de son PulseAudio ou PipeWire ; vérifiez la sortie sélectionnée dans les réglages Son de votre bureau, puis réessayez'
	}
};

export const linuxDe: LinuxMessages = {
	usability: {
		profileHint:
			'Speichert Einstellungen, Aussehen und Overlay-Position auf diesem Computer, ohne API-Schlüssel. Nur bei gestoppter Sitzung laden und Geräte prüfen. Anwendungen müssen erneut ausgewählt werden.',
		profileMissing: 'Ein Audiogerät fehlt; der Systemstandard ist ausgewählt. Vor dem Start prüfen.'
	},
	theme: {
		note: 'System folgt dem hellen oder dunklen Stil Ihrer Arbeitsumgebung. Das Untertitel-Overlay behält seine eigenen Farben.'
	},
	textSize: {
		note: 'Vergrößert oder verkleinert den Text dieses Fensters. Das Untertitel-Overlay behält seine eigene Größe.'
	},
	applications: {
		recovery:
			'Wählen Sie die Anwendung erneut aus, sobald sie geöffnet ist und Ton abspielt. Anderes Systemaudio wird nie automatisch ausgewählt.',
		unsupported:
			'Die Anwendungsaufnahme benötigt einen PulseAudio- oder PipeWire-Soundserver, und keiner antwortet. Aktualisieren Sie, sobald er läuft.',
		hint: 'Nimmt die ausgewählte Anwendung und ihre Hilfsprozesse auf, einschließlich ihrer Benachrichtigungen. Bei einem Browser können mehrere Tabs enthalten sein. Eine Anwendung kommt in die Liste, wenn sie Ton abspielt: Starten Sie die Wiedergabe und aktualisieren Sie.',
		empty:
			'Keine Anwendung spielt Ton ab. Starten Sie die Wiedergabe in der Anwendung und aktualisieren Sie.'
	},
	devices: {
		idleFallback:
			'Ein gespeichertes Audiogerät ist nicht verfügbar. Die nächste Sitzung verwendet den Systemstandard.'
	},
	whisper: {
		graphicsNote:
			'Schneller, wenn der Computer einen geeigneten hat; sonst, oder wenn er versagt, läuft Whisper auf dem Prozessor.'
	},
	window: {
		minimizeToTray: 'In den Statusbereich minimieren',
		keepRunning: 'Im Statusbereich weiterlaufen lassen, wenn ich dieses Fenster schließe',
		keepRunningNote:
			'Standardmäßig aus, sodass die Schaltfläche zum Schließen wie gewohnt beendet. Ist die Option an, untertitelt die Sitzung nach dem Schließen weiter, und das Symbol im Statusbereich ist der Weg zurück.',
		needsDesktop: 'Erfordert die Desktop-App – eine Browser-Vorschau hat kein Statussymbol.'
	},
	zoom: {
		privacy:
			'Beim Teilen wird Untertiteltext an Zoom gesendet, auch wenn die Untertitel auf diesem Computer entstehen.'
	},
	key: {
		saved: 'Im Schlüsselbund des Systems gespeichert · nur an den Anbieter gesendet',
		desc: {
			before:
				'Im Schlüsselbund des Systems gespeichert und nur an den Anbieter gesendet. Benötigt Zugriff auf'
		},
		removePrompt: {
			body: (name: string) =>
				`Der ${name}-Schlüssel wird aus dem Schlüsselbund des Systems gelöscht. Um diese Engine wieder zu nutzen, müssen Sie den Schlüssel erneut einfügen.`
		}
	},
	transcript: {
		recovery: {
			note: 'Schreibt die fertigen Zeilen alle paar Sekunden auf diesen Computer, damit ein Absturz oder ein Stromausfall die Sitzung nicht mitnimmt. Verlässt nie den Rechner, enthält weder Audio noch API-Schlüssel und wird gelöscht, sobald Sie speichern, leeren oder dies ausschalten.'
		}
	},
	prompt: {
		recovery: {
			body: (lines: number, savedAt: string) =>
				lines === 1
					? `Die App wurde mit 1 nicht gespeicherten Zeile im Protokoll geschlossen. Sie wurde um ${savedAt} lokal zwischengespeichert und hat diesen Computer nicht verlassen.`
					: `Die App wurde mit ${lines} nicht gespeicherten Zeilen im Protokoll geschlossen. Sie wurden um ${savedAt} lokal zwischengespeichert und haben diesen Computer nicht verlassen.`
		},
		activeSession: {
			noteBefore:
				'Um das Fenster wegzulegen, ohne etwas zu beenden, verwenden Sie In den Statusbereich minimieren – oder aktivieren Sie',
			noteEmphasis: 'Im Statusbereich weiterlaufen lassen, wenn ich dieses Fenster schließe'
		},
		trayHide: {
			bodyBefore:
				'Sie haben festgelegt, dass die App beim Schließen dieses Fensters im Statusbereich weiterläuft, also verschwindet sie vom Bildschirm',
			bodyAfter:
				'Ihr Symbol bleibt dort, wo Ihre Arbeitsumgebung Statussymbole zeigt, in der oberen Leiste oder der Kontrollleiste – von dort öffnen Sie die App, blenden das Overlay ein oder aus, beenden die Sitzung oder schließen die App. Unter GNOME benötigt das Symbol die Erweiterung AppIndicator.',
			noteEmphasis: 'Im Statusbereich weiterlaufen lassen, wenn ich dieses Fenster schließe',
			hide: 'Verstanden – in den Statusbereich'
		}
	},
	error: {
		deviceEnumeration: 'Der Soundserver konnte die Audiogeräte nicht auflisten',
		keychain:
			'Der Schlüsselbund des Systems hat die Anfrage abgelehnt. Prüfen Sie, ob GNOME Keyring oder KWallet läuft und entsperrt ist',
		openLink: 'Die Seite konnte in keinem Browser geöffnet werden',
		micStream:
			'Das Mikrofon sendet kein Audio mehr. Prüfen Sie die Verbindung in den Audio-Einstellungen Ihrer Arbeitsumgebung und versuchen Sie es erneut',
		micCapture:
			'Die Mikrofonaufnahme ist fehlgeschlagen. Prüfen Sie in den Audio-Einstellungen Ihrer Arbeitsumgebung, ob das Mikrofon angeschlossen und nicht stummgeschaltet ist, und starten Sie erneut',
		micNone:
			'An diesen Computer ist kein Mikrofon angeschlossen. Schließen Sie eines an oder wählen Sie Systemaudio',
		systemCapture:
			'Die Aufnahme des Systemaudios ist fehlgeschlagen. Sie benötigt einen PulseAudio- oder PipeWire-Soundserver; prüfen Sie die ausgewählte Ausgabe in den Audio-Einstellungen Ihrer Arbeitsumgebung und versuchen Sie es erneut'
	}
};
