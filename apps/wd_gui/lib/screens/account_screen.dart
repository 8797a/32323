import 'dart:async';

import 'package:flutter/material.dart';
import 'package:lucide_icons_flutter/lucide_icons.dart';

import '../models/account.dart';
import '../state/account_controller.dart';
import '../state/app_controller.dart';
import '../state/usage_reporter.dart';
import '../widgets/account_cover.dart';

/// The signed-in user's page.
class AccountScreen extends StatelessWidget {
  const AccountScreen({
    required this.controller,
    required this.account,
    super.key,
  });

  final AppController controller;
  final AccountController account;

  String _text(String zh, String en) =>
      controller.strings.catalogId.startsWith('zh') ? zh : en;

  Future<void> _signOut(BuildContext context) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(_text('退出登录？', 'Sign out?')),
        content: Text(_text('当前连接会断开。', 'The connection will be closed.')),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(_text('取消', 'Cancel')),
          ),
          FilledButton(
            key: const ValueKey('account-sign-out-confirm'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(_text('退出登录', 'Sign out')),
          ),
        ],
      ),
    );
    if (confirmed != true) return;
    await controller.disconnect();
    await account.signOut();
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: account,
    builder: (context, _) {
      final user = account.user;
      if (user == null) return const Scaffold();
      return Scaffold(
        body: SingleChildScrollView(
          child: Stack(
            children: [
              const Positioned(
                top: 0,
                left: 0,
                right: 0,
                child: AccountCover(),
              ),
              if (Navigator.canPop(context))
                const Positioned(
                  top: 12,
                  left: 12,
                  child: BackButton(color: Colors.white),
                ),
              Padding(
                padding: const EdgeInsets.fromLTRB(20, 124, 20, 32),
                child: Center(
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 800),
                    child: LayoutBuilder(
                      builder: (context, constraints) {
                        final wide = constraints.maxWidth >= 620;
                        return Column(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            _header(context, user, wide),
                            const SizedBox(height: 24),
                            _stats(context, user, wide),
                            const SizedBox(height: 16),
                            if (!user.plan.allowed) ...[
                              Text(
                                planRefusal(_text, user.plan.reason),
                                style: TextStyle(
                                  color: Theme.of(context).colorScheme.error,
                                ),
                              ),
                              const SizedBox(height: 16),
                            ],
                            _menus(context, user, wide),
                          ],
                        );
                      },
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

  Widget _header(BuildContext context, UserAccount user, bool wide) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final align = wide ? CrossAxisAlignment.start : CrossAxisAlignment.center;
    final name = Column(
      crossAxisAlignment: align,
      mainAxisSize: MainAxisSize.min,
      children: [
        Wrap(
          spacing: 10,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            Text(user.name, style: theme.textTheme.titleLarge),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 3),
              decoration: ShapeDecoration(
                color: colors.primaryContainer,
                shape: const StadiumBorder(),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                spacing: 4,
                children: [
                  Icon(
                    LucideIcons.crown,
                    size: 12,
                    color: colors.onPrimaryContainer,
                  ),
                  Text(
                    user.plan.planName.isEmpty
                        ? _text('无套餐', 'No plan')
                        : user.plan.planName,
                    style: theme.textTheme.labelSmall?.copyWith(
                      color: colors.onPrimaryContainer,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
        Text('${user.email} · ID ${user.id}', style: theme.textTheme.bodySmall),
      ],
    );
    final buttons = OutlinedButton.icon(
      key: const ValueKey('account-refresh'),
      onPressed: () => unawaited(account.refresh()),
      icon: const Icon(LucideIcons.refreshCw, size: 15),
      label: Text(_text('刷新', 'Refresh')),
    );
    final avatar = AccountAvatar(size: 112, name: user.name);
    if (!wide) {
      return Column(spacing: 12, children: [avatar, name, buttons]);
    }
    return Row(
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        avatar,
        const SizedBox(width: 18),
        Expanded(child: name),
        const SizedBox(width: 12),
        buttons,
      ],
    );
  }

  static String _bytes(int bytes) {
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    var value = bytes < 0 ? 0.0 : bytes.toDouble();
    var unit = 0;
    while (value >= 1024 && unit < units.length - 1) {
      value /= 1024;
      unit++;
    }
    final digits = unit == 0 || value >= 100 ? 0 : 1;
    return '${value.toStringAsFixed(digits)} ${units[unit]}';
  }

  Widget _stats(BuildContext context, UserAccount user, bool wide) {
    final plan = user.plan;
    final expiresAt = plan.expiresAt;
    final left = expiresAt?.difference(DateTime.now());
    final String time;
    var timeUnit = '';
    if (!plan.active) {
      time = '—';
    } else if (left == null) {
      time = _text('长期', 'No expiry');
    } else {
      // A part of a day still counts as a day left.
      time = '${left.isNegative ? 0 : (left.inSeconds / 86400).ceil()}';
      timeUnit = _text(' 天', ' days');
    }
    final remaining = plan.remainingBytes;
    final cells = <Widget>[
      _stat(
        context,
        LucideIcons.calendarDays,
        _text('剩余时间', 'Time left'),
        time,
        timeUnit,
      ),
      _stat(
        context,
        LucideIcons.gauge,
        _text('剩余流量', 'Data left'),
        !plan.active
            ? '—'
            : remaining == null
            ? _text('不限', 'Unlimited')
            : _bytes(remaining),
        remaining == null || plan.totalBytes <= 0
            ? ''
            : ' / ${_bytes(plan.totalBytes)}',
      ),
      _stat(
        context,
        LucideIcons.activity,
        _text('今日已用', 'Used today'),
        _bytes(plan.dailyUsedBytes),
        plan.dailyLimitBytes > 0 ? ' / ${_bytes(plan.dailyLimitBytes)}' : '',
      ),
      _stat(
        context,
        LucideIcons.monitorSmartphone,
        _text('绑定设备', 'Devices'),
        '${user.devices.length}',
        '',
      ),
    ];
    final perRow = wide ? 4 : 2;
    return _card(
      context,
      Padding(
        padding: const EdgeInsets.symmetric(vertical: 8),
        child: Column(
          children: [
            for (var i = 0; i < cells.length; i += perRow)
              Row(
                children: [
                  for (final cell in cells.skip(i).take(perRow))
                    Expanded(child: cell),
                ],
              ),
          ],
        ),
      ),
    );
  }

  Widget _stat(
    BuildContext context,
    IconData icon,
    String label,
    String value,
    String unit,
  ) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 22, vertical: 10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 4,
        children: [
          Row(
            spacing: 7,
            children: [
              Icon(icon, size: 15, color: theme.colorScheme.onSurfaceVariant),
              Flexible(child: Text(label, style: theme.textTheme.bodySmall)),
            ],
          ),
          Text.rich(
            TextSpan(
              text: value,
              style: theme.textTheme.headlineSmall?.copyWith(
                fontWeight: FontWeight.w700,
              ),
              children: [
                TextSpan(text: unit, style: theme.textTheme.bodySmall),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _menus(BuildContext context, UserAccount user, bool wide) {
    final devices = _card(
      context,
      Column(
        children: [
          for (final device in user.devices)
            ListTile(
              leading: const Icon(LucideIcons.monitorSmartphone, size: 17),
              title: Text(device.name.isEmpty ? device.platform : device.name),
              subtitle: Text(
                [
                  device.platform,
                  if (device.lastSeenAt != null) device.lastSeenAt!,
                ].join(' · '),
              ),
              trailing: device.current
                  ? Text(
                      _text('本机', 'This device'),
                      style: Theme.of(context).textTheme.bodySmall,
                    )
                  : null,
            ),
        ],
      ),
    );
    final session = _card(
      context,
      _item(
        context,
        LucideIcons.logOut,
        _text('退出登录', 'Sign out'),
        key: const ValueKey('account-sign-out'),
        color: Theme.of(context).colorScheme.error,
        onTap: () => unawaited(_signOut(context)),
      ),
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 16,
      children: [if (user.devices.isNotEmpty) devices, session],
    );
  }

  Widget _item(
    BuildContext context,
    IconData icon,
    String title, {
    required VoidCallback onTap,
    required Color color,
    Key? key,
  }) {
    final colors = Theme.of(context).colorScheme;
    return ListTile(
      key: key,
      onTap: onTap,
      leading: Container(
        width: 32,
        height: 32,
        decoration: BoxDecoration(
          color: colors.surfaceContainer,
          borderRadius: BorderRadius.circular(9),
        ),
        child: Icon(icon, size: 17, color: color),
      ),
      title: Text(title, style: TextStyle(color: color)),
    );
  }

  Widget _card(BuildContext context, Widget child) {
    final colors = Theme.of(context).colorScheme;
    return Material(
      color: colors.surface,
      clipBehavior: Clip.antiAlias,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(18),
        side: BorderSide(color: colors.outlineVariant),
      ),
      child: child,
    );
  }
}
