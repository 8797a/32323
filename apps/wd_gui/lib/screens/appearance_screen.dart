import 'package:flutter/material.dart';
import 'package:lucide_icons_flutter/lucide_icons.dart';

import '../models/app_models.dart';
import '../state/app_controller.dart';
import '../widgets/common.dart';

/// The Settings section. It follows the system theme until the switch is used.
class AppearanceScreen extends StatelessWidget {
  const AppearanceScreen({required this.controller, super.key});

  final AppController controller;

  Future<void> _setDark(BuildContext context, bool dark) async {
    final saved = await controller.setTheme(
      dark ? ThemePreference.dark : ThemePreference.light,
    );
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
      return PageFrame(
        title: strings.get('settings'),
        contentWidth: 880,
        child: RowTileTheme(
          child: ContentGroup(
            title: strings.get('theme'),
            children: [
              ContentSection(
                padding: RowInsets.tile,
                child: SwitchListTile(
                  key: const ValueKey('settings-dark-mode'),
                  contentPadding: EdgeInsets.zero,
                  secondary: const Icon(LucideIcons.sunMoon),
                  title: Text(strings.get('theme_dark')),
                  value: Theme.of(context).brightness == Brightness.dark,
                  onChanged: (dark) => _setDark(context, dark),
                ),
              ),
            ],
          ),
        ),
      );
    },
  );
}
