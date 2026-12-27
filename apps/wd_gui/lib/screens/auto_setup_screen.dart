import 'dart:async';

import 'package:flutter/material.dart';

import '../state/app_controller.dart';
import 'terms_screen.dart';

/// First run without a wizard: accepts the terms, registers the account and
/// opens Home. Only a failure needs the user.
class AutoSetupScreen extends StatefulWidget {
  const AutoSetupScreen({required this.controller, super.key});

  final AppController controller;

  @override
  State<AutoSetupScreen> createState() => _AutoSetupScreenState();
}

class _AutoSetupScreenState extends State<AutoSetupScreen> {
  Timer? _timer;
  String? _error;
  bool _working = false;

  AppController get app => widget.controller;

  @override
  void initState() {
    super.initState();
    // A pending registration finishes in the engine; ask again until it has.
    _timer = Timer.periodic(
      const Duration(seconds: 2),
      (_) => unawaited(_setUp()),
    );
    WidgetsBinding.instance.addPostFrameCallback((_) => unawaited(_setUp()));
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  Future<void> _setUp() async {
    if (!mounted ||
        _working ||
        _error != null ||
        app.onboardingComplete ||
        app.busy ||
        app.onboardingOperationPending) {
      return;
    }
    _working = true;
    try {
      if (!app.onboardingTermsAccepted &&
          !await app.setOnboardingTermsAccepted(true)) {
        if (mounted) setState(() => _error = app.lastError);
        return;
      }
      final done = await app.finishOnboarding();
      if (mounted && !done && app.lastError != null) {
        setState(() => _error = app.lastError);
      }
    } finally {
      _working = false;
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    body: Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (_error case final error?) ...[
              Text(error, textAlign: TextAlign.center),
              const SizedBox(height: 16),
              FilledButton(
                onPressed: () {
                  setState(() => _error = null);
                  unawaited(_setUp());
                },
                child: Text(app.strings.get('retry')),
              ),
            ] else ...[
              const SizedBox.square(
                dimension: 34,
                child: CircularProgressIndicator(strokeWidth: 3),
              ),
              const SizedBox(height: 16),
              Text(app.strings.get('app_loading')),
            ],
            const SizedBox(height: 24),
            Text(
              '使用本软件即表示接受服务条款',
              style: Theme.of(context).textTheme.bodySmall,
              textAlign: TextAlign.center,
            ),
            TextButton(
              key: const ValueKey('setup-terms'),
              onPressed: () => Navigator.of(context).push(
                MaterialPageRoute<void>(builder: (_) => const TermsScreen()),
              ),
              child: const Text('服务条款'),
            ),
          ],
        ),
      ),
    ),
  );
}
