// The home page in English. French and German have the same parts, which their type holds them
// to: a sentence added here and not there does not compile.
//
// Text is Markdown for its links, bold and code, with the addresses of the guides as they are in
// docs/ (`installing.md#linux`). Numbers come from the app (../facts.ts). What the page claims
// follows docs/store-listing-next.md, and what it says of privacy follows docs/privacy.md.

import type { Facts } from '../facts';
import type { GroupId, GuideId } from '../guides';

/** Something the app does. `since` names the version that brings it: until that version is out,
 *  the page says so beside it. `later` is a sentence about what a version adds to it. */
export interface Feature {
	name: string;
	text: string;
	since?: string;
	later?: { text: string; since: string };
}

const feature = (name: string, text: string, since?: string): Feature => ({ name, text, since });

export const en = ({ count, checked, languages }: Facts) => ({
	/** What a search result and a shared link say. */
	title: 'Live Translation & Subtitles for Windows, Mac and Linux',
	description: `Free live captions for talks, calls and videos. Subtitles work offline with Whisper; translate into ${count.gemini} languages with your own API key.`,
	/** What the picture that comes with a shared link shows. */
	card: 'A slide with live captions in English and German across its lower part.',

	skip: 'Skip to content',
	top: 'Back to top',
	nav: {
		label: 'Site',
		features: 'Features',
		engines: 'Engines and prices',
		privacy: 'Privacy',
		guides: 'Guides',
		download: 'Download'
	},
	languages: 'This page in other languages',

	hero: {
		title: 'Live captions and translation on any screen',
		lead: 'A free app that listens to a microphone or to your computer’s sound and writes what is being said over your slides, your call or your video. It works offline, or translates with a cloud service you choose.',
		stores: {
			windows: 'Microsoft Store',
			mac: 'Mac App Store',
			linux: 'Linux packages'
		},
		facts:
			'Free and open source, with no account. For Windows 11, macOS 15 on Apple silicon, and Linux.',
		demo: {
			label: 'What the audience sees: a talk given in French, captioned in English and German.',
			choose: 'Captions in',
			first: 'English',
			second: 'German',
			both: 'Both',
			pause: 'Pause',
			play: 'Play'
		}
	},

	overview: {
		title: 'You run one window. Everyone else reads the captions.',
		lead: 'The person in charge works in the window below. The audience only sees the strip of captions, on the projector, in the call or over the film.',
		picture:
			'The app before a session: the choice of translation or subtitles, the sound to listen to and the engine on the left, and a checklist with every step ready on the right.',
		steps: [
			feature(
				'Choose the sound',
				'A microphone in the room, everything the computer plays, a single application, or the room and the computer together.'
			),
			feature(
				'Choose the engine',
				'A speech model that runs on your computer, or a cloud service through your own key. The price per hour is beside each one.'
			),
			feature(
				'Place the captions',
				'Drag the strip to where people look and lock it there. From then on, clicks go through it to whatever is underneath.'
			)
		],
		after:
			'A checklist then tests the sound level and the key, and **Rehearse** plays a sample talk through the whole chain, so you can see it work before anyone arrives.'
	},

	chapters: [
		{
			id: 'offline',
			title: 'Offline subtitles, free of charge',
			lead: 'Download a speech model once, and the app writes subtitles without a connection, an account or a key. Nothing that is said leaves the computer.',
			picture: {
				name: 'engines',
				alt: 'The choice of engine for subtitles: On this computer, free, is selected above Mistral, Gemini and OpenAI with their prices per hour, then the Whisper model, switches for words as they are spoken and for the graphics processor, and the button that tests the computer.'
			},
			features: [
				{
					name: 'Whisper, in 99 languages',
					text: 'Four models from 31 to 547 MB, for an old laptop or a fast one. It detects the language by itself if you like, and uses the graphics processor — or Snapdragon’s Hexagon NPU — when it can.',
					later: {
						text: 'Words appear as they are spoken, and a test finds the best model for your computer.',
						since: '2.7.0'
					}
				},
				feature(
					'Cohere Transcribe, in 14',
					'More accurate and faster than Whisper in the languages it knows, on the processor alone.'
				),
				feature(
					'Into English, offline too',
					'Whisper can translate any of its languages into English without a connection.'
				),
				feature(
					'A reserve for the cloud',
					'If a cloud service stops in the middle of a session, one click hands its sound to the model on your computer. The transcript carries on.'
				)
			],
			more: '[Offline captions with Whisper and Cohere](local-whisper.md)'
		},
		{
			id: 'translation',
			title: `Live translation into ${count.gemini} languages`,
			lead: `With your own key for Google Gemini, Qwen, DeepL or OpenAI, captions appear in another language a moment after the words are spoken.`,
			picture: {
				name: 'languages',
				alt: 'The live view of a session: one sentence in French, with its translation into English and into German underneath, in large type.'
			},
			features: [
				feature(
					'Two languages at once',
					'One above the other in the same strip. The original can stay underneath in small type, for those who follow the speaker.'
				),
				{
					name: 'Names spelled right',
					text: 'Give the engine your speakers, institutions and technical terms, one by one or as a list of up to 1,000.',
					later: { text: 'DeepL follows a glossary from your DeepL account.', since: '2.7.0' }
				},
				feature(
					'Right-to-left scripts',
					'Arabic, Hebrew, Persian and Urdu are set as they are read, beside a language that runs the other way.'
				)
			],
			more: '[Caption languages of every engine](language-coverage.md)',
			table: {
				summary: `All ${languages.length} languages and variants, and which service translates into each`,
				language: 'Language',
				yes: 'yes',
				no: 'no'
			}
		},
		{
			id: 'overlay',
			title: 'Over slides, calls, films and games',
			lead: 'The captions have a transparent window of their own, in front of everything else. It remembers its place for each arrangement of screens and changes nothing in the program underneath.',
			picture: {
				name: 'appearance',
				alt: 'The caption settings: presets, size, typeface, colours and backing, with the contrast ratio and a sample over a bright slide and over a dark one.'
			},
			features: [
				feature(
					'Readable from the last row',
					'Size, typeface, colours and backing, tried on a bright slide and a dark one, with the contrast measured.'
				),
				feature(
					'Three ways to set the lines',
					'Fill the strip, keep the lines short, or choose *Stable reading*, where the text moves up one whole line at a time.'
				),
				feature(
					'Saved places',
					'Keep up to six, such as the foot of the projector and the top of the laptop, and move between them in one click.'
				),
				feature(
					'A second display',
					'Captions of its own, in the same language or in the other one.',
					'2.7.0'
				),
				feature(
					'Without the “um”',
					'Hesitations are left out on screen, from a list you can edit. The transcript keeps them.'
				),
				feature(
					'Inside Zoom',
					'Send one language to the meeting’s own captions. Participants turn them on in Zoom and install nothing.'
				),
				feature(
					'In a game',
					'Follow voice chat in another language, in windowed or borderless mode. Nothing is injected into the game.'
				)
			],
			more: '[Caption layout](caption-layout.md) and [captions in Zoom](zoom-captions.md)'
		},
		{
			id: 'transcript',
			title: 'A transcript to keep, or not',
			lead: 'Everything captioned is also in a transcript with times. It stays in memory, and nothing is written to disk unless you save it.',
			picture: {
				name: 'transcript',
				alt: 'The transcript during a session, with times, a marker named Q&A, the speakers from the room and from the call, and the export options set to a Word document.'
			},
			features: [
				{
					name: 'Word, Markdown, text, SRT, WebVTT',
					text: 'With or without the times, the original speech and your markers.',
					later: { text: 'Word puts two languages side by side.', since: '2.7.0' }
				},
				feature(
					'Markers and search',
					'Mark where a talk or a question begins, and find any word while the session goes on.'
				),
				feature(
					'The last few minutes',
					'Copy the last 5, 10 or 30 minutes for someone who came in late.'
				),
				feature(
					'History and recovery',
					'Both off until you turn them on. History keeps past sessions on your computer, to search and open again; recovery brings the captions back after a crash.'
				)
			],
			more: '[Exporting](transcript-export.md) and [keeping transcripts](transcript-history.md)'
		},
		{
			id: 'recordings',
			title: 'Recordings and dictation',
			lead: 'The same speech models work when nobody is watching.',
			picture: {
				name: 'recording',
				alt: 'Transcribe a recording: the file interview.m4a, 45 minutes long, the model, the spoken language and the Transcribe button.'
			},
			features: [
				feature(
					'Transcribe a recording',
					'Turn an interview, a lecture or a video into a transcript with times, then save it as a Word document or as subtitles for the video. The file is read on your computer, at no cost: MP3, M4A, MP4, WAV, FLAC, Opus, WebM and more.',
					'2.7.0'
				),
				feature(
					'Dictate',
					'Speak, click **Stop & copy** and paste the text anywhere, translated if you wish. It appears neither in the captions nor in the transcript.'
				)
			],
			more: '[Transcribing a recording](recordings.md)'
		},
		{
			id: 'running',
			title: 'For whoever runs the event',
			lead: 'Somebody has to keep the captions going while the others listen. This is what they have at hand.',
			picture: {
				name: 'running',
				alt: 'The controls during a session: the engine and languages in use, the level of each source, the estimated cost so far, the size of the captions, saved places and a notice for the audience.'
			},
			features: [
				feature(
					'Profiles',
					'Save the whole setup of a room or a meeting: engine, languages, sound, look and place.'
				),
				feature(
					'Breaks',
					'**Pause** closes the connection, and the bill with it. A notice such as “Back soon” takes the place of the captions.'
				),
				feature(
					'A limit on spending',
					'The estimated cost is always in view. A silent session can pause itself, and a warning comes at the cost or the duration you set.'
				),
				feature(
					'Each voice captioned once',
					'On loudspeakers the microphone hears the call as well. The app can leave out what it has already captioned.'
				),
				feature(
					'Shortcuts',
					'For everything that cannot wait. Two of them, pause and hide, can work while your slides are full screen.'
				),
				feature(
					'When something fails',
					'The message names what stopped, a microphone or a connection, and gives you the button to go on.'
				),
				feature(
					'An interface you can use',
					'In English, French or German, light or dark, with text up to 150% and every control within reach of the keyboard and a screen reader.'
				)
			],
			more: '[Captioning an event](captioning-an-event.md) and [accessibility](accessibility.md)'
		}
	],

	comingWith: (version: string) => `from version ${version}`,

	engines: {
		title: 'Which engine, and what it costs',
		lead: 'The app is free. A cloud service bills you directly, on your own account and key; the app sells nothing and takes no share.',
		choices: [
			['No connection, or nothing may leave the room', 'Whisper or Cohere, on your computer'],
			['The widest choice of languages', 'Gemini'],
			['The lowest price for a translation, or an Asian language', 'Qwen'],
			['Subtitles from the cloud, for a slow computer', 'Gemini or Mistral'],
			['A paid DeepL plan already', 'DeepL, still experimental']
		],
		caption:
			'Cost of one hour of sound from one source, in US dollars. A second source or a second caption language counts as another.',
		head: {
			engine: 'Engine',
			does: 'What it writes',
			cost: 'Per hour',
			sound: 'Where the sound goes'
		},
		free: 'Free',
		key: 'Get a key',
		subtitles: 'Subtitles',
		translation: 'Translation',
		local: {
			name: 'Whisper and Cohere Transcribe',
			does: 'Subtitles in 99 languages with Whisper or 14 with Cohere, live or from a recording. Translation into English with Whisper.',
			sound:
				'Nowhere. Only the download of the model uses the connection, 31 MB to 1.3 GB from Hugging Face (plus Qualcomm AI Hub for Hexagon NPU models on Snapdragon).'
		},
		cloud: {
			gemini: {
				name: 'Google Gemini',
				does: `Translation into ${count.gemini} languages. Subtitles in the language spoken.`,
				sound:
					'To Google. With a free key, Google [may use it to improve its products](https://aistudio.google.com/docs/terms), and people may review it, except in the EEA, Switzerland and the United Kingdom.'
			},
			openai: {
				name: 'OpenAI',
				does: `Translation into ${count.openai} languages. Subtitles in the language spoken.`,
				sound: 'To OpenAI.'
			},
			deepl: {
				name: 'DeepL',
				does: `Translation into ${count.deepl} languages. Needs a paid API plan, and is experimental: it has yet to run in a live session.`,
				sound: 'To DeepL, in Cologne, Germany.'
			},
			qwen: {
				name: 'Qwen LiveTranslate',
				does: `Translation into ${count.qwen} languages, among them Chinese, Cantonese, Japanese, Korean, Thai, Vietnamese, Indonesian, Hindi, Bengali and Urdu.`,
				sound: 'To Alibaba Cloud, in Singapore.'
			},
			mistral: {
				name: 'Mistral',
				does: 'Subtitles in the language spoken, in 46 languages and dialects by Mistral’s count.',
				sound:
					'To Mistral, which may use it to improve its services unless you [turn that off](https://help.mistral.ai/en/articles/455207-can-i-opt-out-of-my-input-or-output-data-being-used-for-training).'
			}
		},
		sources: `Prices from [Google](https://aistudio.google.com/docs/pricing), [OpenAI](https://developers.openai.com/api/docs/pricing), [Mistral](https://docs.mistral.ai/models/voxtral-mini-transcribe-realtime-3-1) and [Alibaba Cloud](https://www.alibabacloud.com/help/en/model-studio/model-pricing), checked on ${checked('gemini')}. DeepL does not publish its price for speech; this one is reported by others, and was checked on ${checked('deepl')}. Gemini and Qwen cost more the more there is to translate, hence a range. Prices change: the app shows the one it knows and the day it was checked.`,
		more: '[Choosing a cloud engine and getting a key](cloud-engines.md)'
	},

	privacy: {
		title: 'Where your words go',
		lead: 'The developer runs no server, has no accounts and collects no statistics, so there is nobody in the middle.',
		points: [
			feature(
				'On your computer',
				'With Whisper and Cohere, sound and recordings stay on your computer. Speech that waits its turn is in a temporary file, deleted by the app.'
			),
			feature(
				'With a cloud service',
				'The sound goes straight to the provider, under your own account. The app asks you before the first session with each one, and says what it may do with the sound.'
			),
			feature(
				'Your keys',
				'They are kept by Windows Credential Manager, the macOS Keychain or the Linux keyring, and sent only to the provider they belong to.'
			),
			feature(
				'Your transcripts',
				'Nothing is written to disk until you export, or turn on the history or the recovery copy. Zoom receives text, never sound, and only while you share.'
			)
		],
		more: '[Read the privacy policy](privacy.md)'
	},

	questions: {
		title: 'Before you install',
		list: [
			feature(
				'Does it work with Teams, Google Meet or Webex?',
				'Yes. It captions whatever your computer plays, so it needs nothing from the meeting and does not join it. Zoom can also show the captions to its participants.'
			),
			feature(
				'Do the people I caption for install anything?',
				'No. They read the captions on your screen or on the projector. In a call, share the whole screen and not one window, because the captions are a window of their own.'
			),
			feature(
				'How accurate is it?',
				'It depends on the voice, the microphone, the language and the engine. Try it with your own speakers and room before the day.'
			),
			feature(
				'Will it run on my computer?',
				'It needs Windows 11, a Mac with Apple silicon and macOS 15, or a 64-bit Intel or AMD Linux. There is no version for Windows 10, for Intel Macs or for phones.'
			),
			feature(
				'Who makes it?',
				'[Frédérick Madore](https://www.frederickmadore.com/), under the MIT licence. The [source code](https://github.com/fmadore/Live-translation) is on GitHub, and so is the place to [report a problem](https://github.com/fmadore/Live-translation/issues).'
			)
		]
	},

	guides: {
		title: 'Guides',
		lead: 'Step by step, with what to do when something goes wrong.',
		all: 'All guides, with what each is about',
		/** The names of the guides and of their groups, for a page in another language. The guides
		 *  themselves are in English, and ../guides.ts has their own names. */
		groups: null as Record<GroupId, string> | null,
		titles: null as Record<GuideId, string> | null
	},

	download: {
		title: 'Download',
		version: (version: string, date: string) =>
			`Version ${version}, ${date}. [What is new](changelog.md)`,
		stores:
			'The Microsoft Store and the Mac App Store update the app by themselves. They check each version first, so a new one reaches them some days after GitHub.',
		windows: {
			name: 'Windows',
			needs: 'Windows 11, Intel, AMD or ARM',
			store: 'Microsoft Store',
			file: 'Installer from GitHub',
			notes: [
				'In a terminal: `winget install 9PFB8LR3RR9X`',
				'The installer is for Intel and AMD. It is not signed, so [Windows shows a warning](installing.md#the-installer-from-github).',
				'Offline subtitles need a processor with AVX2, which some older and low-cost ones lack.'
			]
		},
		mac: {
			name: 'macOS',
			needs: 'macOS 15 or later, Apple silicon',
			store: 'Mac App Store',
			file: 'Disk image from GitHub',
			notes: [
				'With Homebrew: `brew install --cask fmadore/tap/live-translation`',
				'macOS asks for the microphone and for system audio the first time. The app never records the screen.'
			]
		},
		linux: {
			name: 'Linux',
			needs: '64-bit Intel or AMD, PulseAudio or PipeWire',
			notes: [
				'The captions stay in front of slides in full screen under X11, and from the version after 2.7.0 [on Wayland too](installing.md#linux).',
				'Capturing a single application works from the version after 2.7.0.'
			]
		},
		help: '[Installing, step by step](installing.md) and [troubleshooting](troubleshooting.md)'
	},

	footer: {
		label: 'More',
		privacy: 'Privacy policy',
		changelog: 'What is new',
		support: 'Support',
		source: 'Source code',
		developers: 'For developers',
		credit: `Made by [Frédérick Madore](https://www.frederickmadore.com/). Free and open source, under the [MIT licence](https://github.com/fmadore/Live-translation/blob/main/LICENSE), with [third-party licences](https://github.com/fmadore/Live-translation/tree/main/src-tauri/resources/licenses) (the Windows ARM64 Store package includes Qualcomm QNN runtime libraries under Qualcomm’s AI Stack License).`,
		zoom: 'Zoom is a trademark of Zoom Communications, Inc.; Qualcomm, Snapdragon and Hexagon are trademarks of Qualcomm Incorporated. Neither has any part in this app.'
	}
});

export type Content = ReturnType<typeof en>;
