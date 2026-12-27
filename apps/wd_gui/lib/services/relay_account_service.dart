import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:shared_preferences/shared_preferences.dart';

import '../models/account.dart';
import 'account_service.dart';

const _configuredRelayUrl = String.fromEnvironment('WD_RELAY_URL');

/// The account API, reached only through the relay. The client holds no key
/// and never learns the website's address.
///
/// Build with `--dart-define=WD_RELAY_URL=https://.../index.php`.
class RelayAccountService implements AccountService {
  RelayAccountService({
    String? relayUrl,
    this.timeout = const Duration(seconds: 8),
  }) : relay = Uri.parse(
         relayUrl ??
             (_configuredRelayUrl.isEmpty
                 ? 'http://127.0.0.1:8082/index.php'
                 : _configuredRelayUrl),
       );

  final Uri relay;
  final Duration timeout;

  static const _tokenKey = 'account_token';
  static const _userKey = 'account_user';
  static const _deviceKey = 'account_device_id';

  @override
  Future<UserAccount?> restore() async {
    final preferences = await SharedPreferences.getInstance();
    if (preferences.getString(_tokenKey) == null) return null;
    final cached = _cachedUser(preferences);
    try {
      return await refresh();
    } on AccountException catch (error) {
      if (error.sessionEnded) return null;
      // Offline or the server is down: stay signed in with what was last seen.
      return cached;
    }
  }

  @override
  Future<UserAccount> signIn(String email, String password) async {
    final preferences = await SharedPreferences.getInstance();
    final data = await _send(
      'login',
      body: {
        'email': email,
        'password': password,
        'device_id': await _deviceId(preferences),
        'device_name': _deviceName(),
        'platform': Platform.operatingSystem,
      },
    );
    final token = data['token'];
    final user = data['user'];
    if (token is! String || user is! Map) {
      throw const AccountException('server_error');
    }
    await preferences.setString(_tokenKey, token);
    var account = UserAccount.fromJson({
      ...data,
      ...user.cast<String, Object?>(),
      'checked_at': DateTime.now().toIso8601String(),
    });
    await _cacheUser(preferences, account);
    try {
      // Only `me` lists the devices.
      account = await refresh();
    } on AccountException {
      // The sign-in itself succeeded.
    }
    return account;
  }

  @override
  Future<UserAccount> refresh() async {
    final preferences = await SharedPreferences.getInstance();
    final data = await _authorized(preferences, 'me');
    final user = data['user'];
    if (user is! Map) throw const AccountException('server_error');
    final account = UserAccount.fromJson({
      ...data,
      ...user.cast<String, Object?>(),
      'checked_at': DateTime.now().toIso8601String(),
    });
    await _cacheUser(preferences, account);
    return account;
  }

  @override
  Future<PlanState> reportUsage(
    String sessionId,
    int upTotal,
    int downTotal,
  ) async {
    final preferences = await SharedPreferences.getInstance();
    final data = await _authorized(
      preferences,
      'usage',
      body: {
        'session_uuid': sessionId,
        'up_total': upTotal,
        'down_total': downTotal,
      },
    );
    if (data['allowed'] is! bool) {
      throw const AccountException('server_error');
    }
    final plan = PlanState.fromJson(data);
    final cached = _cachedUser(preferences);
    if (cached != null) {
      await _cacheUser(preferences, cached.withPlan(plan, DateTime.now()));
    }
    return plan;
  }

  @override
  Future<void> signOut() async {
    final preferences = await SharedPreferences.getInstance();
    try {
      await _authorized(preferences, 'logout', body: const {});
    } finally {
      await _forget(preferences);
    }
  }

  Future<Map<String, Object?>> _authorized(
    SharedPreferences preferences,
    String action, {
    Map<String, Object?>? body,
  }) async {
    final token = preferences.getString(_tokenKey);
    if (token == null) throw const AccountException('invalid_token');
    try {
      return await _send(action, body: body, token: token);
    } on AccountException catch (error) {
      if (error.sessionEnded) await _forget(preferences);
      rethrow;
    }
  }

  Future<Map<String, Object?>> _send(
    String action, {
    Map<String, Object?>? body,
    String? token,
  }) async {
    final local = const {'127.0.0.1', 'localhost'}.contains(relay.host);
    // Passwords and tokens leave this machine only over HTTPS.
    if (relay.scheme != 'https' && !local) {
      throw const AccountException('server_error');
    }
    final client = HttpClient()..connectionTimeout = timeout;
    final int status;
    final String text;
    try {
      final url = relay.replace(queryParameters: {'a': action});
      (status, text) = await () async {
        final request = body == null
            ? await client.getUrl(url)
            : await client.postUrl(url);
        request.followRedirects = false;
        if (token != null) request.headers.set('X-Device-Token', token);
        if (body != null) {
          final bytes = utf8.encode(jsonEncode(body));
          request.headers.contentType = ContentType.json;
          request.contentLength = bytes.length;
          request.add(bytes);
        }
        final response = await request.close();
        return (
          response.statusCode,
          await response.transform(utf8.decoder).join(),
        );
      }().timeout(timeout);
    } on TimeoutException {
      throw const AccountException('network');
    } on IOException {
      throw const AccountException('network');
    } on FormatException {
      throw const AccountException('server_error');
    } finally {
      client.close(force: true);
    }

    // A rejected request can be an empty 404, so there may be nothing to read.
    Object? decoded;
    try {
      decoded = jsonDecode(text);
    } on FormatException {
      decoded = null;
    }
    if (decoded is! Map) throw const AccountException('server_error');
    final data = decoded['data'];
    if (status == 200 && decoded['success'] == true && data is Map) {
      return data.cast<String, Object?>();
    }
    // logout answers with an empty list.
    if (status == 200 && decoded['success'] == true) return const {};
    final errors = decoded['errors'];
    final code = errors is Map ? errors['code'] : null;
    throw AccountException(
      code is String
          ? code
          : (status == 429 ? 'too_many_attempts' : 'server_error'),
      decoded['message'] is String ? decoded['message'] as String : '',
    );
  }

  Future<String> _deviceId(SharedPreferences preferences) async {
    final saved = preferences.getString(_deviceKey);
    if (saved != null) return saved;
    final random = Random.secure();
    final id = List.generate(
      16,
      (_) => random.nextInt(256).toRadixString(16).padLeft(2, '0'),
    ).join();
    await preferences.setString(_deviceKey, id);
    return id;
  }

  String _deviceName() {
    try {
      return Platform.localHostname;
    } on Object {
      return Platform.operatingSystem;
    }
  }

  UserAccount? _cachedUser(SharedPreferences preferences) {
    final saved = preferences.getString(_userKey);
    if (saved == null) return null;
    try {
      return UserAccount.fromJson(
        (jsonDecode(saved) as Map).cast<String, Object?>(),
      );
    } on Object {
      return null;
    }
  }

  Future<void> _cacheUser(SharedPreferences preferences, UserAccount account) =>
      preferences.setString(_userKey, jsonEncode(account.toJson()));

  Future<void> _forget(SharedPreferences preferences) async {
    await preferences.remove(_tokenKey);
    await preferences.remove(_userKey);
  }
}
