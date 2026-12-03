const encoder = new TextEncoder();
export async function sha256Bytes(input: BufferSource): Promise<Uint8Array> { return new Uint8Array(await crypto.subtle.digest('SHA-256', input)); }
export async function sha256Hex(input: string): Promise<string> { return bytesToHex(await sha256Bytes(encoder.encode(input))); }
export async function doubleSha256Bytes(input: BufferSource): Promise<Uint8Array> { return sha256Bytes(await sha256Bytes(input)); }
export async function doubleSha256Hex(input: Uint8Array): Promise<string> { return bytesToHex(await doubleSha256Bytes(input)); }
export function bytesToHex(bytes: Uint8Array): string { return Array.from(bytes, byte => byte.toString(16).padStart(2, '0')).join(''); }
export function hexToBytes(hex: string): Uint8Array { if (!/^(?:[0-9a-fA-F]{2})*$/.test(hex)) throw new Error('Hex string must contain complete bytes'); return Uint8Array.from(hex.match(/.{2}/g) ?? [], byte => Number.parseInt(byte, 16)); }
export function concatBytes(...parts: Uint8Array[]): Uint8Array { const output = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0)); let offset = 0; for (const part of parts) { output.set(part, offset); offset += part.length; } return output; }
export function leadingZeroBits(hex: string): number { if (!/^[0-9a-f]*$/i.test(hex)) throw new Error('Hash must be hexadecimal'); let bits = 0; for (const char of hex) { const nibble = Number.parseInt(char, 16); if (nibble === 0) bits += 4; else { bits += Math.clz32(nibble) - 28; break; } } return bits; }