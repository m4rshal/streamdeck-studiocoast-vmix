# Namespace and profile migration

| Item | Previous | Current |
|---|---|---|
| Plugin UUID | dev.mikanseilaboratory.vmix | com.m4rshal.vmix |
| Action UUID prefix | dev.mikanseilaboratory.vmix. | com.m4rshal.vmix. |
| Plugin directory | dev.mikanseilaboratory.vmix.sdPlugin | com.m4rshal.vmix.sdPlugin |

The 63 registered Action UUIDs were changed together; their suffixes were retained. Stream Deck treats the new UUID as a different plugin. Existing actions and global settings are not automatically transferred. The old installation is not automatically removed.

## Safe manual transition

1. Export or back up existing Stream Deck profiles and preserve the old plugin installation and settings.
2. Install the new package alongside the old plugin.
3. Recreate the required actions under vMix [m4rshal], preserving target, input, appearance and feedback settings. Reconfigure global vMix instances as necessary.
4. Test the duplicated profile, including key sequences and encoder settings, before using it live.
5. Remove the old plugin only after verifying the replacement and retaining a recoverable backup.

Direct profile UUID replacement and global settings migration have not been implemented or validated. Do not modify live profile internals without a backup. No automatic conversion utility is currently provided.
