import 'dart:async';

import 'package:flutter/material.dart';
import 'package:lucide_icons_flutter/lucide_icons.dart';
import 'package:url_launcher/url_launcher.dart';

import '../core/legal_links.dart';
import '../services/account_service.dart';
import '../state/account_controller.dart';
import '../state/app_controller.dart';
import '../state/usage_reporter.dart';
import '../widgets/account_cover.dart';
import 'terms_screen.dart';

/// Sign-in comes before first-run setup. The service terms are read and
/// accepted here.
class LoginScreen extends StatefulWidget {
  const LoginScreen({
    required this.controller,
    required this.account,
    super.key,
  });

  final AppController controller;
  final AccountController account;

  @override
  State<LoginScreen> createState() => _LoginScreenState();
}

class _LoginScreenState extends State<LoginScreen> {
  late bool _agreed = widget.controller.onboardingTermsAccepted;
  final _email = TextEditingController();
  final _password = TextEditingController();
  bool _obscured = true;

  @override
  void dispose() {
    _email.dispose();
    _password.dispose();
    super.dispose();
  }

  String _text(String zh, String en) =>
      widget.controller.strings.catalogId.startsWith('zh') ? zh : en;

  void _say(String message) {
    ScaffoldMessenger.of(context)
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(message)));
  }

  /// Nothing starts before the box is ticked and the choice is saved.
  Future<bool> _accept() async {
    if (!_agreed) {
      _say(_text('请先阅读并同意服务条款', 'Accept the terms of service first'));
      return false;
    }
    if (widget.controller.onboardingTermsAccepted) return true;
    final saved = await widget.controller.setOnboardingTermsAccepted(true);
    if (!saved && mounted) {
      _say(widget.controller.strings.get('operation_failed'));
    }
    return saved;
  }

  Future<void> _signIn() async {
    final email = _email.text.trim();
    final password = _password.text;
    if (email.isEmpty || password.isEmpty) {
      _say(_text('请输入邮箱和密码', 'Enter your email and password'));
      return;
    }
    if (!await _accept() || !mounted) return;
    await widget.account.signIn(email, password);
    final failure = widget.account.failure;
    if (mounted && failure != null) _say(_failureMessage(failure));
  }

  String _failureMessage(AccountException failure) => switch (failure.code) {
    'bad_credentials' => _text('邮箱或密码错误', 'Wrong email or password'),
    'no_plan' || 'banned' => planRefusal(_text, failure.code),
    'device_limit' => _text(
      '该平台已绑定其他设备，请先解绑',
      'Another device of this kind is already linked',
    ),
    'too_many_attempts' => _text(
      '尝试次数过多，请稍后再试',
      'Too many attempts. Try again later',
    ),
    'network' => _text('无法连接账号服务器', 'Cannot reach the account server'),
    _ => _text('登录失败，请重试', 'Sign-in failed. Try again'),
  };

  Future<void> _openPrivacy() => launchUrl(
    Uri.parse(kCloudflareLegalLinks[1].$2),
    mode: LaunchMode.externalApplication,
  );

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final busy = widget.account.busy;
    final buttonStyle = ButtonStyle(
      minimumSize: const WidgetStatePropertyAll(Size.fromHeight(46)),
      shape: WidgetStatePropertyAll(
        RoundedRectangleBorder(borderRadius: BorderRadius.circular(11)),
      ),
    );
    return Scaffold(
      body: SingleChildScrollView(
        child: Stack(
          children: [
            const Positioned(top: 0, left: 0, right: 0, child: AccountCover()),
            Padding(
              padding: const EdgeInsets.fromLTRB(24, 118, 24, 24),
              child: Center(
                child: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 320),
                  child: Column(
                    children: [
                      const AccountAvatar(
                        size: 112,
                        icon: LucideIcons.userRound,
                      ),
                      const SizedBox(height: 12),
                      Text(
                        _text('还没有登录', 'You are not signed in'),
                        style: theme.textTheme.titleLarge,
                        textAlign: TextAlign.center,
                      ),
                      const SizedBox(height: 4),
                      Text(
                        _text(
                          '使用账号邮箱和密码登录',
                          'Sign in with your email and password',
                        ),
                        style: theme.textTheme.bodySmall,
                        textAlign: TextAlign.center,
                      ),
                      const SizedBox(height: 24),
                      TextField(
                        key: const ValueKey('login-email'),
                        controller: _email,
                        enabled: !busy,
                        autofocus: true,
                        keyboardType: TextInputType.emailAddress,
                        textInputAction: TextInputAction.next,
                        autocorrect: false,
                        decoration: InputDecoration(
                          labelText: _text('邮箱', 'Email'),
                        ),
                      ),
                      const SizedBox(height: 12),
                      TextField(
                        key: const ValueKey('login-password'),
                        controller: _password,
                        enabled: !busy,
                        obscureText: _obscured,
                        enableSuggestions: false,
                        autocorrect: false,
                        onSubmitted: (_) => unawaited(_signIn()),
                        decoration: InputDecoration(
                          labelText: _text('密码', 'Password'),
                          suffixIcon: IconButton(
                            onPressed: () =>
                                setState(() => _obscured = !_obscured),
                            icon: Icon(
                              _obscured ? LucideIcons.eye : LucideIcons.eyeOff,
                              size: 16,
                            ),
                          ),
                        ),
                      ),
                      const SizedBox(height: 16),
                      FilledButton.icon(
                        key: const ValueKey('login-submit'),
                        style: buttonStyle,
                        onPressed: busy ? null : () => unawaited(_signIn()),
                        icon: busy
                            ? const SizedBox.square(
                                dimension: 16,
                                child: CircularProgressIndicator(
                                  strokeWidth: 2,
                                ),
                              )
                            : const Icon(LucideIcons.logIn, size: 16),
                        label: Text(_text('登录', 'Sign in')),
                      ),
                      const SizedBox(height: 20),
                      CheckboxListTile(
                        key: const ValueKey('login-agree'),
                        value: _agreed,
                        controlAffinity: ListTileControlAffinity.leading,
                        contentPadding: EdgeInsets.zero,
                        onChanged: busy
                            ? null
                            : (value) =>
                                  setState(() => _agreed = value ?? false),
                        title: Text(
                          _text(
                            '我已阅读并同意服务条款和隐私政策',
                            'I accept the terms of service and privacy policy',
                          ),
                          style: theme.textTheme.bodySmall,
                        ),
                      ),
                      Wrap(
                        alignment: WrapAlignment.center,
                        spacing: 8,
                        children: [
                          TextButton(
                            key: const ValueKey('login-terms'),
                            onPressed: () => Navigator.of(context).push(
                              MaterialPageRoute<void>(
                                builder: (_) => const TermsScreen(),
                              ),
                            ),
                            child: Text(_text('服务条款', 'Terms of service')),
                          ),
                          TextButton(
                            onPressed: () => unawaited(_openPrivacy()),
                            child: Text(_text('隐私政策', 'Privacy policy')),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
