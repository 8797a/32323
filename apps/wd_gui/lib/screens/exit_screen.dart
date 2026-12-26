import 'package:flutter/material.dart';

import '../core/wd_theme.dart';
import '../state/app_controller.dart';
import '../widgets/exit_picker.dart';

/// The Exit section: choose WARP or a chain (including VPN Gate countries)
/// in place of the removed Profiles page.
class ExitScreen extends StatelessWidget {
  const ExitScreen({
    required this.controller,
    this.onOpenChainProxy,
    super.key,
  });

  final AppController controller;
  final VoidCallback? onOpenChainProxy;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: controller,
    builder: (context, _) {
      final strings = controller.strings;
      final theme = Theme.of(context);
      return Material(
        color: WDTokens.of(context).canvas,
        child: SafeArea(
          bottom: false,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(20, 18, 20, 12),
                child: Align(
                  alignment: AlignmentDirectional.centerStart,
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 720),
                    child: Text(
                      strings.get('region_mode'),
                      key: const ValueKey('exit-page-title'),
                      style: theme.textTheme.headlineSmall,
                    ),
                  ),
                ),
              ),
              const Divider(height: 1),
              Expanded(
                child: Center(
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 720),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 20),
                      child: ExitPickerPage(
                        app: controller,
                        onOpenChainProxy: onOpenChainProxy,
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
      );
    },
  );
}
