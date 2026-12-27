import 'package:flutter/material.dart';
import 'package:lucide_icons_flutter/lucide_icons.dart';

import '../models/app_models.dart';
import '../state/account_controller.dart';
import '../state/app_controller.dart';
import '../widgets/common.dart';
import '../widgets/tv_input_scope.dart';
import 'account_screen.dart';
import 'shell_screen.dart';

/// The Settings section. The theme follows the system until one is chosen.
class AppearanceScreen extends StatelessWidget {
  const AppearanceScreen({required this.controller, super.key});

  final AppController controller;

  Future<void> _setTheme(BuildContext context, ThemePreference value) async {
    final saved = await controller.setTheme(value);
    if (saved || !context.mounted) return;
    ScaffoldMessenger.of(context)
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(content: Text(controller.strings.get('operation_failed'))),
      );
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: controller,
    builder: (context, _) {
      final strings = controller.strings;
      String labelOf(ThemePreference value) => strings.get(switch (value) {
        ThemePreference.system => 'theme_system',
        ThemePreference.light => 'theme_light',
        ThemePreference.dark => 'theme_dark',
      });
      // Without the rail there is no avatar, so Settings carries the entry.
      final account = AccountScope.maybeOf(context);
      final needsEntry =
          MediaQuery.sizeOf(context).width < ShellScreen.railBreakpoint ||
          TvInputScope.enabled(context);
      return PageFrame(
        title: strings.get('settings'),
        contentWidth: 880,
        child: RowTileTheme(
          child: ContentList(
            children: [
              if (account != null && needsEntry)
                LinkRow(
                  icon: LucideIcons.userRound,
                  title: account.user?.name ?? '',
                  subtitle: account.user?.email,
                  onTap: () => Navigator.of(context).push(
                    MaterialPageRoute<void>(
                      builder: (_) => AccountScreen(
                        controller: controller,
                        account: account,
                      ),
                    ),
                  ),
                ),
              ContentSection(
                padding: RowInsets.tile,
                child: ExpansionTile(
                  key: const ValueKey('settings-theme'),
                  tilePadding: EdgeInsets.zero,
                  shape: const Border(),
                  collapsedShape: const Border(),
                  leading: const Icon(LucideIcons.sunMoon),
                  title: Text(strings.get('theme')),
                  subtitle: Text(labelOf(controller.themePreference)),
                  children: [
                    RadioGroup<ThemePreference>(
                      groupValue: controller.themePreference,
                      onChanged: (value) {
                        if (value != null) _setTheme(context, value);
                      },
                      child: Column(
                        children: [
                          for (final value in ThemePreference.values)
                            RadioListTile<ThemePreference>(
                              contentPadding: EdgeInsets.zero,
                              value: value,
                              title: Text(labelOf(value)),
                            ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      );
    },
  );
}
