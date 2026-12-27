import 'package:shared_preferences/shared_preferences.dart';

import '../models/account.dart';

class AccountException implements Exception {
  const AccountException(this.code, [this.message = '']);

  /// An `errors.code` of the website API, or `network` or `server_error`.
  final String code;

  /// The website's own explanation, when it sent one.
  final String message;

  /// The stored token no longer works and the user has to sign in again.
  bool get sessionEnded => code == 'invalid_token' || code == 'unbound';

  @override
  String toString() => 'AccountException($code)';
}

/// The one place the account backend plugs in: implement this and hand it to
/// `WDBootstrap(accountService: ...)`.
abstract interface class AccountService {
  /// The signed-in user from the last run, or null.
  Future<UserAccount?> restore();

  Future<UserAccount> signIn(String email, String password);

  /// Reads the plan and devices again.
  Future<UserAccount> refresh();

  /// Reports one connection's running totals in bytes and returns the plan
  /// after the website has deducted them.
  Future<PlanState> reportUsage(String sessionId, int upTotal, int downTotal);

  Future<void> signOut();
}

/// Sample data for the UI preview and tests. Do not ship a release with it.
class DemoAccountService implements AccountService {
  static const _key = 'demo_account_signed_in';

  static final PlanState _plan = PlanState(
    allowed: true,
    active: true,
    planName: '专业版',
    expiresAt: DateTime(2027, 12, 31),
    totalBytes: 200 * 1024 * 1024 * 1024,
    remainingBytes: 138 * 1024 * 1024 * 1024,
  );

  static final UserAccount _sample = UserAccount(
    id: '100086',
    email: 'demo@example.com',
    plan: _plan,
    devices: const [
      AccountDevice(platform: 'windows', name: 'DEMO-PC', current: true),
    ],
    checkedAt: DateTime(2027),
  );

  @override
  Future<UserAccount?> restore() async {
    final preferences = await SharedPreferences.getInstance();
    return preferences.getBool(_key) == true ? _sample : null;
  }

  @override
  Future<UserAccount> signIn(String email, String password) async {
    final preferences = await SharedPreferences.getInstance();
    await preferences.setBool(_key, true);
    return _sample;
  }

  @override
  Future<UserAccount> refresh() async =>
      _sample.withPlan(_plan, DateTime.now());

  @override
  Future<PlanState> reportUsage(
    String sessionId,
    int upTotal,
    int downTotal,
  ) async => _plan;

  @override
  Future<void> signOut() async {
    final preferences = await SharedPreferences.getInstance();
    await preferences.remove(_key);
  }
}
