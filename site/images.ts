// The width and height of a picture, so that a page keeps its place while the picture loads.

/** Of a WebP file, in pixels. https://developers.google.com/speed/webp/docs/riff_container */
export function imageSize(file: Buffer): { width: number; height: number } {
	const kind = file.toString('latin1', 12, 16);
	if (file.toString('latin1', 0, 4) !== 'RIFF' || file.toString('latin1', 8, 12) !== 'WEBP')
		throw new Error('The pictures of the site are WebP');
	if (kind === 'VP8X')
		return { width: file.readUIntLE(24, 3) + 1, height: file.readUIntLE(27, 3) + 1 };
	if (kind === 'VP8L') {
		const bits = file.readUInt32LE(21);
		return { width: (bits & 0x3fff) + 1, height: ((bits >> 14) & 0x3fff) + 1 };
	}
	return { width: file.readUInt16LE(26) & 0x3fff, height: file.readUInt16LE(28) & 0x3fff };
}
