// The guides on the site, in the order the sidebar, the list of guides and the home page give
// them. Their text is Markdown in docs/, which is also what GitHub shows. A guide added here is on
// the site; a page of docs/ that is not here is a note for developers, and the site sends its old
// address to GitHub.
//
// `title` is what the site calls the guide. `search` is the title of the page in a search result,
// where it stands alone, and `description` the sentence under it.

export const GROUPS = [
	{
		id: 'start',
		title: 'Getting started',
		guides: [
			{
				page: 'installing',
				title: 'Installing and updating',
				search: 'Install on Windows, Mac or Linux',
				description:
					'Which file to download, what Windows and macOS ask the first time, the first start, updates, and removing the app with everything it kept.'
			},
			{
				page: 'captioning-an-event',
				title: 'Captioning an event',
				search: 'How to add live captions to a talk, call or hybrid event',
				description:
					'Live captions for a lecture, a video call or a hybrid meeting: what to prepare the day before, what to check in the room, and what to do during breaks.'
			},
			{
				page: 'troubleshooting',
				title: 'Troubleshooting',
				search: 'Captions do not appear, stop or lag: troubleshooting',
				description:
					'What to do when no captions appear, a source stops, a key is refused, captions come late or the overlay stays behind another window.'
			}
		]
	},
	{
		id: 'engines',
		title: 'Engines and languages',
		guides: [
			{
				page: 'local-whisper',
				title: 'Offline captions',
				search: 'Offline live captions with Whisper or Cohere Transcribe',
				description:
					'Live subtitles without a connection: which Whisper or Cohere model to download, the graphics processor, translation into English, and a reserve for the cloud.'
			},
			{
				page: 'cloud-engines',
				title: 'Cloud engines and keys',
				search: 'Gemini, OpenAI, DeepL, Qwen or Mistral for live captions',
				description:
					'How to choose between the cloud services for live captions and translation, where to get an API key for each, what they cost, and what they do with the sound.'
			},
			{
				page: 'qwen-livetranslate',
				title: 'Setting up Qwen',
				search: 'Set up Qwen LiveTranslate with an Alibaba Cloud key',
				description:
					'Get an API key from Alibaba Cloud Model Studio in Singapore, step by step, for live translation into 60 languages, many of them Asian.'
			},
			{
				page: 'language-coverage',
				title: 'Caption languages',
				search: 'Languages for live captions and translation, by engine',
				description:
					'Which languages Whisper, Cohere, Gemini, OpenAI, DeepL, Qwen and Mistral understand and translate into, and how to find and pin yours.'
			},
			{
				page: 'names-and-terms',
				title: 'Names and terms',
				search: 'Get names and technical terms right in live captions',
				description:
					'Give the speech engine a list of speakers, institutions and jargon so that captions spell them right, one at a time or up to 1,000 from a file.'
			}
		]
	},
	{
		id: 'screen',
		title: 'On screen',
		guides: [
			{
				page: 'caption-layout',
				title: 'Caption layout',
				search: 'Place and set captions over slides or a second display',
				description:
					'Move and lock the captions, save places for them, choose between three reading layouts, use a second display and leave out filler words.'
			},
			{
				page: 'zoom-captions',
				title: 'Captions in Zoom',
				search: 'Send live translated captions into a Zoom meeting',
				description:
					'Put live or translated captions in Zoom’s own caption bar with the meeting’s caption API token. Participants install nothing. Works with a free Zoom account.'
			},
			{
				page: 'accessibility',
				title: 'Accessibility',
				search: 'Accessibility: keyboard, screen reader, larger text',
				description:
					'Working with the app by keyboard or with a screen reader, larger text, contrast themes and reduced motion, and captions that are easy to read.'
			}
		]
	},
	{
		id: 'session',
		title: 'During a session',
		guides: [
			{
				page: 'usability',
				title: 'Controls and profiles',
				search: 'Pause, profiles, shortcuts and spending limits',
				description:
					'Start, pause and stop captions, save profiles, dictate, set a limit on cloud spending, show a notice during breaks, and every keyboard shortcut.'
			},
			{
				page: 'application-capture',
				title: 'Capturing one application',
				search: 'Caption one application’s sound on Windows, Mac or Linux',
				description:
					'Caption a single program, such as a browser or a call, and leave out music and notifications from the others. On Windows, macOS and Linux.'
			}
		]
	},
	{
		id: 'transcripts',
		title: 'Transcripts',
		guides: [
			{
				page: 'recordings',
				title: 'Transcribing a recording',
				search: 'Transcribe an audio or video file offline, for free',
				description:
					'Turn an MP3, M4A, MP4 or WAV recording into text with times or into SRT subtitles, on your own computer with Whisper or Cohere. No key, no upload.'
			},
			{
				page: 'transcript-export',
				title: 'Exporting a transcript',
				search: 'Export captions to Word, SRT, WebVTT, Markdown or text',
				description:
					'Save a caption session as a Word document, subtitles, Markdown or plain text, with or without times, the original speech and your markers.'
			},
			{
				page: 'transcript-history',
				title: 'Keeping transcripts',
				search: 'Keep, search and reopen caption transcripts',
				description:
					'Turn on the local history to keep past sessions on your computer, name and search them, export several at once, and recover one after a crash.'
			}
		]
	}
] as const satisfies readonly {
	id: string;
	title: string;
	guides: readonly { page: string; title: string; search: string; description: string }[];
}[];

export type GuideId = (typeof GROUPS)[number]['guides'][number]['page'];
export type GroupId = (typeof GROUPS)[number]['id'];

export interface Guide {
	page: GuideId;
	title: string;
	search: string;
	description: string;
}

export const GUIDES: Guide[] = GROUPS.flatMap<Guide>(({ guides }) => [...guides]);

/** Every page of docs/ that the site publishes, by its name without `.md`. The changelog is
 *  drawn from docs/release-notes.md. */
export const PUBLISHED = new Set<string>([
	...GUIDES.map(({ page }) => page),
	'privacy',
	'changelog'
]);
