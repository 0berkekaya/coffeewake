// Platforms report whether effects are allowed, not a numeric glass level.
export function transparencyLevel(
  manual: number,
  followSystem: boolean,
  reduced: boolean,
  backdropAvailable: boolean,
) {
  if (!backdropAvailable) return 0;
  if (followSystem) return reduced ? 0 : 50;
  return manual;
}
