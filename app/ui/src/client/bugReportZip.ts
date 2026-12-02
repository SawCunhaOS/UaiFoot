/**
 * Montagem local do arquivo `.zip` de relatorio de bug no navegador (sem rede).
 *
 * Usa formato PKZIP 2.0 (metodo Store, flags UTF-8 e CRC-32 IEEE) identico ao
 * `bug_report.rs` do host desktop.
 */

export interface ZipInputEntry {
  name: string;
  data: Uint8Array;
}

export interface BugReportZipInput {
  autosaveBytes?: Uint8Array | null;
  replayJson?: string;
  tracingLogs?: readonly string[];
}

export interface BuiltBugReportZip {
  bytes: Uint8Array;
  includedAutosave: boolean;
  includedReplay: boolean;
  includedLogs: boolean;
}

const TEXT_ENCODER = new TextEncoder();
const TEXT_DECODER = new TextDecoder();

/** Calcula CRC-32 IEEE 802.3 (polinomio refletido 0xEDB88320). */
export function crc32Ieee(data: Uint8Array): number {
  let crc = 0xffffffff;
  for (let i = 0; i < data.length; i += 1) {
    crc ^= data[i] ?? 0;
    for (let bit = 0; bit < 8; bit += 1) {
      const mask = -(crc & 1);
      crc = (crc >>> 1) ^ (0xedb88320 & mask);
    }
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function writeU16LE(view: DataView, offset: number, value: number): void {
  view.setUint16(offset, value & 0xffff, true);
}

function writeU32LE(view: DataView, offset: number, value: number): void {
  view.setUint32(offset, value >>> 0, true);
}

/** Monta um arquivo `.zip` Store-mode valido em memoria. */
export function buildZipBytes(entries: readonly ZipInputEntry[]): Uint8Array {
  const encodedEntries = entries.map((entry) => ({
    nameBytes: TEXT_ENCODER.encode(entry.name),
    data: entry.data,
    crc: crc32Ieee(entry.data),
  }));

  let localTotal = 0;
  let cdTotal = 0;
  for (const item of encodedEntries) {
    localTotal += 30 + item.nameBytes.length + item.data.length;
    cdTotal += 46 + item.nameBytes.length;
  }

  const totalSize = localTotal + cdTotal + 22;
  const out = new Uint8Array(totalSize);
  const view = new DataView(out.buffer);

  const offsets: number[] = [];
  let cursor = 0;

  for (const item of encodedEntries) {
    offsets.push(cursor);
    writeU32LE(view, cursor, 0x04034b50); // Local File Header signature
    writeU16LE(view, cursor + 4, 20); // version needed (2.0)
    writeU16LE(view, cursor + 6, 0x0800); // UTF-8 filename flag
    writeU16LE(view, cursor + 8, 0); // Store (0)
    writeU16LE(view, cursor + 10, 0); // mod time
    writeU16LE(view, cursor + 12, 0x0021); // mod date (1980-01-01)
    writeU32LE(view, cursor + 14, item.crc);
    writeU32LE(view, cursor + 18, item.data.length);
    writeU32LE(view, cursor + 22, item.data.length);
    writeU16LE(view, cursor + 26, item.nameBytes.length);
    writeU16LE(view, cursor + 28, 0); // extra length
    cursor += 30;

    out.set(item.nameBytes, cursor);
    cursor += item.nameBytes.length;
    out.set(item.data, cursor);
    cursor += item.data.length;
  }

  const cdOffset = cursor;
  for (let i = 0; i < encodedEntries.length; i += 1) {
    const item = encodedEntries[i]!;
    const localOffset = offsets[i] ?? 0;

    writeU32LE(view, cursor, 0x02014b50); // Central Directory signature
    writeU16LE(view, cursor + 4, 20); // version made by
    writeU16LE(view, cursor + 6, 20); // version needed
    writeU16LE(view, cursor + 8, 0x0800); // UTF-8 filename flag
    writeU16LE(view, cursor + 10, 0); // Store (0)
    writeU16LE(view, cursor + 12, 0); // mod time
    writeU16LE(view, cursor + 14, 0x0021); // mod date
    writeU32LE(view, cursor + 16, item.crc);
    writeU32LE(view, cursor + 20, item.data.length);
    writeU32LE(view, cursor + 24, item.data.length);
    writeU16LE(view, cursor + 28, item.nameBytes.length);
    writeU16LE(view, cursor + 30, 0); // extra len
    writeU16LE(view, cursor + 32, 0); // comment len
    writeU16LE(view, cursor + 34, 0); // disk start
    writeU16LE(view, cursor + 36, 0); // internal attrs
    writeU32LE(view, cursor + 38, 0); // external attrs
    writeU32LE(view, cursor + 42, localOffset);
    cursor += 46;

    out.set(item.nameBytes, cursor);
    cursor += item.nameBytes.length;
  }

  // End of Central Directory Record (22 bytes)
  writeU32LE(view, cursor, 0x06054b50);
  writeU16LE(view, cursor + 4, 0);
  writeU16LE(view, cursor + 6, 0);
  writeU16LE(view, cursor + 8, encodedEntries.length);
  writeU16LE(view, cursor + 10, encodedEntries.length);
  writeU32LE(view, cursor + 12, cdTotal);
  writeU32LE(view, cursor + 16, cdOffset);
  writeU16LE(view, cursor + 20, 0);

  return out;
}

/**
 * Monta o `.zip` de relatorio de bug com exatamente:
 * - `autosave.uaifoot` (quando existir)
 * - `replay.json`
 * - `tracing.log`
 */
export function buildBugReportZip(input: BugReportZipInput): BuiltBugReportZip {
  const entries: ZipInputEntry[] = [];
  const hasAutosave = Boolean(input.autosaveBytes && input.autosaveBytes.byteLength > 0);
  if (hasAutosave && input.autosaveBytes) {
    entries.push({ name: 'autosave.uaifoot', data: input.autosaveBytes });
  }

  const replayText =
    input.replayJson && input.replayJson.trim().length > 0 ? input.replayJson : '[]';
  entries.push({ name: 'replay.json', data: TEXT_ENCODER.encode(replayText) });

  const logText = (input.tracingLogs ?? []).join('\n');
  entries.push({ name: 'tracing.log', data: TEXT_ENCODER.encode(logText) });

  return {
    bytes: buildZipBytes(entries),
    includedAutosave: hasAutosave,
    includedReplay: true,
    includedLogs: logText.length > 0,
  };
}

/** Formata `uaifoot-bug-YYYYMMDD-HHMMSS.zip` em UTC. */
export function formatBugReportFileName(now: Date = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  const y = now.getUTCFullYear();
  const m = pad(now.getUTCMonth() + 1);
  const d = pad(now.getUTCDate());
  const hh = pad(now.getUTCHours());
  const mm = pad(now.getUTCMinutes());
  const ss = pad(now.getUTCSeconds());
  return `uaifoot-bug-${y}${m}${d}-${hh}${mm}${ss}.zip`;
}

/** Le e valida Local File Headers, Central Directory e EOCD de um ZIP Store-mode. */
export function parseStoreZipEntries(zipBytes: Uint8Array): Map<string, Uint8Array> {
  const view = new DataView(zipBytes.buffer, zipBytes.byteOffset, zipBytes.byteLength);
  const entries = new Map<string, Uint8Array>();
  const localMeta: Array<{ name: string; crc: number; size: number; offset: number }> = [];
  let cursor = 0;

  while (cursor + 4 <= zipBytes.byteLength) {
    const sig = view.getUint32(cursor, true);
    if (sig !== 0x04034b50) {
      break;
    }
    if (cursor + 30 > zipBytes.byteLength) {
      throw new Error('Cabecalho local ZIP truncado');
    }
    const localOffset = cursor;
    const crc = view.getUint32(cursor + 14, true);
    const size = view.getUint32(cursor + 18, true);
    const nameLen = view.getUint16(cursor + 26, true);
    const extraLen = view.getUint16(cursor + 28, true);
    const nameStart = cursor + 30;
    const dataStart = nameStart + nameLen + extraLen;
    const dataEnd = dataStart + size;
    if (dataStart > zipBytes.byteLength || dataEnd > zipBytes.byteLength) {
      throw new Error('Dados de entrada ZIP truncados');
    }
    const name = TEXT_DECODER.decode(zipBytes.subarray(nameStart, nameStart + nameLen));
    const data = zipBytes.slice(dataStart, dataEnd);
    if (crc32Ieee(data) !== crc) {
      throw new Error(`CRC invalido na entrada ZIP: ${name}`);
    }
    localMeta.push({ name, crc, size, offset: localOffset });
    entries.set(name, data);
    cursor = dataEnd;
  }

  // Valida Central Directory File Headers
  const cdStart = cursor;
  for (const expected of localMeta) {
    if (cursor + 46 > zipBytes.byteLength) {
      throw new Error('Central Directory ZIP truncado');
    }
    if (view.getUint32(cursor, true) !== 0x02014b50) {
      throw new Error('Assinatura Central Directory invalida');
    }
    const crc = view.getUint32(cursor + 16, true);
    const size = view.getUint32(cursor + 20, true);
    const nameLen = view.getUint16(cursor + 28, true);
    const extraLen = view.getUint16(cursor + 30, true);
    const commentLen = view.getUint16(cursor + 32, true);
    const localOffset = view.getUint32(cursor + 42, true);
    const nameStart = cursor + 46;
    const nextCursor = nameStart + nameLen + extraLen + commentLen;
    if (nextCursor > zipBytes.byteLength) {
      throw new Error('Entrada Central Directory truncada');
    }
    const name = TEXT_DECODER.decode(zipBytes.subarray(nameStart, nameStart + nameLen));
    if (
      name !== expected.name ||
      crc !== expected.crc ||
      size !== expected.size ||
      localOffset !== expected.offset
    ) {
      throw new Error(`Central Directory inconsistente para ${expected.name}`);
    }
    cursor = nextCursor;
  }
  const cdSize = cursor - cdStart;

  // Valida End of Central Directory (EOCD)
  if (cursor + 22 > zipBytes.byteLength) {
    throw new Error('EOCD ZIP ausente ou truncado');
  }
  if (view.getUint32(cursor, true) !== 0x06054b50) {
    throw new Error('Assinatura EOCD invalida');
  }
  const totalEntries = view.getUint16(cursor + 10, true);
  const eocdCdSize = view.getUint32(cursor + 12, true);
  const eocdCdOffset = view.getUint32(cursor + 16, true);
  if (totalEntries !== localMeta.length || eocdCdSize !== cdSize || eocdCdOffset !== cdStart) {
    throw new Error('Metadados EOCD divergentes');
  }

  return entries;
}
