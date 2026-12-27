import 'package:flutter/widgets.dart';

import '../models/account.dart';
import '../services/account_service.dart';

/// Who is signed in. The app shows the sign-in page while [user] is null.
class AccountController extends ChangeNotifier {
  AccountController(this.service);

  final AccountService service;

  bool restored = false;
  bool busy = false;
  UserAccount? user;

  /// Why the last sign-in failed.
  AccountException? failure;

  /// Runs while the token still works, before it is revoked.
  Future<void> Function()? beforeSignOut;
  bool _disposed = false;

  bool get failed => failure != null;

  Future<void> restore() async {
    try {
      user = await service.restore();
    } on Object {
      user = null;
    }
    restored = true;
    _notify();
  }

  Future<void> signIn(String email, String password) async {
    if (busy) return;
    busy = true;
    failure = null;
    _notify();
    try {
      user = await service.signIn(email, password);
    } on AccountException catch (error) {
      failure = error;
    } on Object {
      failure = const AccountException('server_error');
    }
    busy = false;
    _notify();
  }

  /// Reads the plan again. Keeps the last known one when the website cannot be
  /// reached.
  Future<void> refresh() async {
    final current = user;
    if (current == null) return;
    try {
      final next = await service.refresh();
      if (user?.id != current.id) return;
      user = next;
    } on AccountException catch (error) {
      handleFailure(error);
      return;
    } on Object {
      return;
    }
    _notify();
  }

  /// What a usage report answered.
  void applyPlan(PlanState plan) {
    final current = user;
    if (current == null) return;
    user = current.withPlan(plan, DateTime.now());
    _notify();
  }

  void handleFailure(AccountException error) {
    final current = user;
    if (current == null) return;
    if (error.sessionEnded) {
      user = null;
      failure = error;
    } else if (error.code == 'banned') {
      user = current.withPlan(
        const PlanState(allowed: false, reason: 'banned'),
        DateTime.now(),
      );
    } else {
      return;
    }
    _notify();
  }

  Future<void> signOut() async {
    try {
      await beforeSignOut?.call();
      await service.signOut();
    } on Object {
      // The local session ends even when the server cannot be reached.
    }
    user = null;
    failure = null;
    _notify();
  }

  void _notify() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    super.dispose();
  }
}

class AccountScope extends InheritedNotifier<AccountController> {
  const AccountScope({
    required AccountController account,
    required super.child,
    super.key,
  }) : super(notifier: account);

  static AccountController? maybeOf(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<AccountScope>()?.notifier;
}
