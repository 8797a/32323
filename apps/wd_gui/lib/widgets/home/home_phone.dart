import 'package:flutter/material.dart';
import 'package:lucide_icons_flutter/lucide_icons.dart';

import '../../core/app_strings.dart';
import '../../core/wd_theme.dart';
import '../../models/app_models.dart';
import '../../state/app_controller.dart';
import '../common.dart';
import '../controller_selector.dart';
import '../wd_logo.dart';
import 'home_details.dart';

/// Phone page heading: the brand.
class HomePhoneHeader extends StatelessWidget {
  const HomePhoneHeader({super.key});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Row(
      children: [
        Semantics(
          label: 'WD',
          header: true,
          excludeSemantics: true,
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              const WDLogo(size: 40),
              const SizedBox(width: WDSpace.s),
              Text('WD', style: theme.textTheme.titleLarge),
            ],
          ),
        ),
      ],
    );
  }
}

typedef _StatusView = ({
  bool scenes,
  String killKey,
  bool alwaysOn,
  bool lockdown,
  bool connected,
  String? transport,
  String? family,
  FrontendSettings outputs,
  bool systemProxy,
});

/// Protection, the session protocol or the outputs a connection will use,
/// and the folded connection details, in one card under the traffic.
class HomeStatusCard extends StatelessWidget {
  const HomeStatusCard({
    required this.controller,
    required this.strings,
    super.key,
  });

  final AppController controller;
  final AppStrings strings;

  @override
  Widget build(BuildContext context) => ControllerSelector<_StatusView>(
    controller: controller,
    active: (app) => app.section == AppSection.home,
    selector: (app) => (
      scenes: app.scenarios.supported,
      killKey: killSwitchStatusKey(
        profile: app.activeProfile,
        snapshot: app.snapshot,
      ),
      alwaysOn: app.snapshot.alwaysOn,
      lockdown: app.snapshot.platformLockdown,
      connected: app.snapshot.isConnected,
      transport: app.snapshot.transport,
      family: app.snapshot.addressFamily,
      outputs: app.activeProfile.frontends,
      systemProxy: app.activeProfile.proxy.systemProxy,
    ),
    builder: _build,
  );

  Widget _build(BuildContext context, _StatusView view) {
    final theme = Theme.of(context);
    final (killIcon, killTone) = killSwitchPresentation(view.killKey);
    final protocol = [
      view.transport,
      view.family,
    ].whereType<String>().where((value) => value.isNotEmpty).join(' · ');
    Widget value(String text, {Color? color}) => Text(
      text,
      textAlign: TextAlign.end,
      style: theme.textTheme.titleSmall?.copyWith(color: color),
    );
    final rows = <Widget>[
      ReadoutRow(
        key: const ValueKey('home-kill-switch'),
        label: strings.get('home_kill_switch'),
        leading: Icon(
          killIcon,
          size: 18,
          color: statusToneColor(context, killTone),
        ),
        value: value(
          strings.get(view.killKey),
          color: killTone == StatusTone.neutral
              ? null
              : statusToneColor(context, killTone),
        ),
      ),
      EncryptionStatus(
        key: const ValueKey('home-encryption'),
        connected: view.connected,
        strings: strings,
      ),
      if (view.alwaysOn)
        ReadoutRow(
          label: strings.get('always_on'),
          icon: LucideIcons.shield,
          value: value(strings.get('on')),
        ),
      if (view.lockdown)
        ReadoutRow(
          label: strings.get('lockdown'),
          icon: LucideIcons.shieldBan,
          value: value(strings.get('on')),
        ),
      if (view.connected)
        ReadoutRow(
          key: const ValueKey('home-protocol'),
          label: strings.get('protocol'),
          icon: LucideIcons.activity,
          value: Text(
            protocol.isEmpty ? strings.get('not_available') : protocol,
            textAlign: TextAlign.end,
            style: WDTheme.readout(context, size: 14),
          ),
        )
      else
        // Idle and failed sessions both list what the next connection
        // will enable.
        Column(
          key: const ValueKey('home-next-outputs'),
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              strings.get('home_outputs_retry'),
              style: theme.textTheme.bodyMedium?.copyWith(
                color: theme.colorScheme.onSurfaceVariant,
              ),
            ),
            const SizedBox(height: WDSpace.xs),
            if (!view.outputs.any && !view.systemProxy)
              Text(strings.get('channel_only_warning'))
            else
              Wrap(
                spacing: WDSpace.xs,
                runSpacing: WDSpace.xs,
                children: [
                  if (view.outputs.tunnel)
                    _OutputTag(strings.tunnelOutputLabel(theme.platform)),
                  if (view.outputs.socks5) const _OutputTag('SOCKS5'),
                  if (view.outputs.http) const _OutputTag('HTTP'),
                  if (view.systemProxy)
                    _OutputTag(strings.get('home_system_proxy')),
                ],
              ),
          ],
        ),
    ];
    return Panel(
      key: const ValueKey('home-status'),
      padding: EdgeInsetsDirectional.fromSTEB(20, view.scenes ? 8 : 18, 20, 4),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (var i = 0; i < rows.length; i++) ...[
            if (i > 0) const SizedBox(height: WDSpace.m),
            rows[i],
          ],
          const SizedBox(height: WDSpace.s),
          Divider(height: 1, color: WDTokens.of(context).hairline),
          HomeDetails(controller: controller, strings: strings),
        ],
      ),
    );
  }
}

/// A configured output named in a quiet tag.
class _OutputTag extends StatelessWidget {
  const _OutputTag(this.label);

  final String label;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return DecoratedBox(
      decoration: BoxDecoration(
        color: theme.colorScheme.surfaceContainerHigh,
        borderRadius: BorderRadius.circular(WDRadii.chip - 2),
      ),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        child: Text(
          label,
          style: theme.textTheme.labelMedium?.copyWith(
            color: theme.colorScheme.onSurface,
            fontWeight: FontWeight.w600,
          ),
        ),
      ),
    );
  }
}
