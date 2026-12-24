// The site's templates are tagged strings. What goes into one is escaped, unless it is HTML that
// one of these made: a sentence with an ampersand or a quotation mark needs no care.

export class Html {
	constructor(readonly text: string) {}
	toString(): string {
		return this.text;
	}
}

type Value = Html | string | number | false | null | undefined | Value[];

export const escape = (text: string): string =>
	text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

function print(value: Value): string {
	if (value === false || value === null || value === undefined) return '';
	if (Array.isArray(value)) return value.map(print).join('');
	return value instanceof Html ? value.text : escape(String(value));
}

export function html(parts: TemplateStringsArray, ...values: Value[]): Html {
	return new Html(parts.reduce((text, part, i) => text + print(values[i - 1]) + part));
}

/** HTML from elsewhere: the Markdown renderer, a drawing read from a file. */
export const raw = (text: string): Html => new Html(text);
