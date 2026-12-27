import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:lucide_icons_flutter/lucide_icons.dart';

import '../core/app_strings.dart';
import '../models/app_models.dart';
import '../state/app_controller.dart';
import '../widgets/common.dart';
import '../widgets/profile_identity_dialog.dart';
import '../widgets/profiles_status.dart';

export 'profiles_hub_screen.dart' show ProfilesScreen;

/// Starts adding a WARP account; used by scene binding pages.
class AddAccountButton extends StatelessWidget {
  const AddAccountButton({required this.controller, super.key});

  final AppController controller;

  @override
  Widget build(BuildContext context) => FilledButton.icon(
    onPressed: controller.profileIdentitiesLoading
        ? null
        : () => showProfileIdentityDialog(context, controller: controller),
    icon: const Icon(LucideIcons.plus),
    label: Text(controller.strings.get('new_profile')),
  );
}

/// Chooses the account a scene draft binds. A pick returns at once and only
/// changes the caller's draft; it never switches, edits or deletes accounts.
/// Adding an account stays available, since the wanted one may not exist yet.
class ScenarioAccountPicker extends StatelessWidget {
  const ScenarioAccountPicker({
    required this.controller,
    required this.boundAccountId,
    required this.onSelected,
    super.key,
  });

  final AppController controller;

  /// The draft's binding; null follows the selected account.
  final String? boundAccountId;
  final ValueChanged<String?> onSelected;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: controller,
    builder: (context, _) {
      final strings = controller.strings;
      return SubPage(
        title: strings.get('scenario_binding'),
        subtitle: strings.get('scenario_account_hint'),
        backLabel: strings.get('back'),
        contentWidth: 880,
        actions: [AddAccountButton(controller: controller)],
        child: controller.profileIdentitiesLoading
            ? const Center(child: CircularProgressIndicator())
            : ContentList(
                children: [
                  _PickerAccountRow(
                    key: const ValueKey('scenario-follow-account'),
                    checked: boundAccountId == null,
                    title: strings.get('scenario_follow_account'),
                    detail: Text(
                      strings
                          .get('scenario_follow_account_hint')
                          .replaceAll(
                            '{account}',
                            profilesSelectedAccountLabel(controller),
                          ),
                    ),
                    onPick: () => onSelected(null),
                  ),
                  for (final profile in controller.profiles)
                    _PickerAccountRow(
                      key: ValueKey('scene-select-account-${profile.id}'),
                      checked: profile.id == boundAccountId,
                      title: strings.accountName(profile),
                      detail: _AccountIdentityLine(
                        state: controller.identityState(profile.id),
                        status: controller.identityStatus(profile.id),
                        strings: strings,
                      ),
                      onPick: () => onSelected(profile.id),
                    ),
                ],
              ),
      );
    },
  );
}

/// One option of [ScenarioAccountPicker]. Activating it picks the option
/// and returns; arrow keys only move focus, so browsing never picks.
class _PickerAccountRow extends StatelessWidget {
  const _PickerAccountRow({
    required this.checked,
    required this.title,
    required this.detail,
    required this.onPick,
    super.key,
  });

  final bool checked;
  final String title;
  final Widget detail;
  final VoidCallback onPick;

  // One node holds the label, the checked state and the activation, as a
  // radio list tile's would.
  @override
  Widget build(BuildContext context) => MergeSemantics(
    child: Semantics(
      checked: checked,
      inMutuallyExclusiveGroup: true,
      child: ListTile(
        contentPadding: const EdgeInsetsDirectional.only(start: 16, end: 16),
        minLeadingWidth: 24,
        horizontalTitleGap: 16,
        minTileHeight: 72,
        minVerticalPadding: 12,
        selected: checked,
        selectedTileColor: Theme.of(
          context,
        ).colorScheme.primary.withValues(alpha: .06),
        // A pick, not a confirmed connection: a dot, no check.
        leading: Icon(
          checked ? LucideIcons.circleDot : LucideIcons.circle,
          size: 24,
        ),
        title: Text(title, maxLines: 2, overflow: TextOverflow.ellipsis),
        subtitle: Padding(
          padding: const EdgeInsets.only(top: 2),
          child: detail,
        ),
        onTap: onPick,
      ),
    ),
  );
}

/// The account's kind in words (with a Zero Trust organization), or why its
/// identity cannot be used. Normal flows always provision an identity, so the
/// warning appears only after a credential is lost or damaged.
class _AccountIdentityLine extends StatelessWidget {
  const _AccountIdentityLine({
    required this.state,
    required this.status,
    required this.strings,
  });

  final ProfileIdentityState state;
  final ProfileIdentityStatus status;
  final AppStrings strings;

  @override
  Widget build(BuildContext context) {
    if (state != ProfileIdentityState.ready) {
      return InlineStatus(
        label: strings.get(switch (state) {
          ProfileIdentityState.missing => 'identity_missing',
          ProfileIdentityState.locked
              when defaultTargetPlatform == TargetPlatform.linux =>
            'linux_keyring_unavailable',
          ProfileIdentityState.locked => 'macos_keychain_locked',
          _ => 'identity_invalid',
        }),
        tone: StatusTone.warning,
      );
    }
    final theme = Theme.of(context);
    final zeroTrust = status.provider == IdentityProvider.zeroTrust;
    final organization = zeroTrust && status.organization.isNotEmpty
        ? ' · ${status.organization}'
        : '';
    // Product names read left to right, so right-to-left text keeps the plus
    // of WARP+ after the name; the line still starts on the reading side.
    final latin = zeroTrust || status.licenseState == LicenseState.warpPlus;
    final rtl = Directionality.of(context) == TextDirection.rtl;
    return Text(
      '${_accountIdentityLabel(status, strings)}$organization',
      textDirection: latin ? TextDirection.ltr : null,
      textAlign: latin && rtl ? TextAlign.right : null,
      style: theme.textTheme.bodyMedium?.copyWith(
        color: theme.colorScheme.onSurfaceVariant,
      ),
    );
  }
}

String _accountIdentityLabel(ProfileIdentityStatus status, AppStrings strings) {
  if (status.provider == IdentityProvider.zeroTrust) {
    return 'Zero Trust';
  }
  if (status.licenseState == LicenseState.warpPlus) {
    return 'WD+';
  }
  return strings.get('warp_free');
}
