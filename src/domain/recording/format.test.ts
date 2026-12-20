import { describe, expect, it } from 'vitest';
import { formatDuration, formatFileSize, formatResolution, formatSeconds } from './format';
import { describeVideo, matchesQuery, type VideoMetadata } from './video';

const video: VideoMetadata = {
  id: 'a',
  title: 'Démo Architecture Locale',
  path: '/v/a.mp4',
  thumbnailPath: null,
  createdAt: '2026-01-01T00:00:00Z',
  durationMs: 252_000,
  width: 1920,
  height: 1080,
  fps: 60,
  sizeBytes: 48 * 1024 * 1024,
};

describe('formatage', () => {
  it('formate les durées', () => {
    expect(formatDuration(252_000)).toBe('04:12');
    expect(formatDuration(3_723_000)).toBe('1:02:03');
    expect(formatDuration(-5)).toBe('00:00');
  });

  it('formate tailles, résolutions et secondes', () => {
    expect(formatFileSize(142 * 1024 * 1024)).toBe('142 Mo');
    expect(formatFileSize(1.25 * 1024 ** 3)).toBe('1,3 Go');
    expect(formatResolution(2160)).toBe('4K');
    expect(formatSeconds(0.5)).toBe('0,5 s');
  });

  it('décrit une vidéo comme le prototype', () => {
    expect(describeVideo(video)).toBe('04:12 · 1080p · 60 fps · 48 Mo');
  });

  it('filtre par titre sans tenir compte de la casse', () => {
    expect(matchesQuery(video, 'architecture')).toBe(true);
    expect(matchesQuery(video, 'algèbre')).toBe(false);
    expect(matchesQuery(video, '  ')).toBe(true);
  });
});
