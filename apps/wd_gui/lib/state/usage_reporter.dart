import 'dart:async';
import 'dart:convert';

import 'package:shared_preferences/shared_preferences.dart';

import '../core/operation_uuid.dart';
import '../models/app_models.dart';
import '../services/account_service.dart';
import 'account_controller.dart';

/// Picks the Chinese or the English wording.
typedef UsageText = String Function(String zh, String en);

/// Why an account may not use the connection.
String planRefusal(UsageText text, String? reason) => switch (reason) {
  'banned' => text('账号已被封禁', 'This account is banned'),
  'unbound' => text('此设备已解绑，请重新登录', 'This device was removed. Sign in again'),
  'no_plan' => text('没有可用套餐或套餐已到期', 'No active plan'),
  'total_exhausted' => text('套餐流量已用完', 'The plan has no data left'),
  'daily_exhausted' => text('今日流量已用完', "Today's data is used up"),
  _ => text('当前账号无法连接', 'This account cannot connect'),
};

/// One connection's traffic, counted from the engine's running counters.
class _Session {
  _Session(this.userId, this.id);

  factory _Session.fromJson(Map<String, Object?> json) =>
      _Session(json['user']! as String, json['id']! as String)
        ..lastUp = json['last_up']! as int
        ..lastDown = json['last_down']! as int
        ..up = json['up']! as int
        ..down = json['down']! as int
        ..reported = json['reported']! as int;

  final String userId;
  final String id;

  /// The engine counters as last read.
  int lastUp = 0;
  int lastDown = 0;

  /// What this connection has moved; only ever grows.
  int up = 0;
  int down = 0;
  int reported = 0;

  int get unreported => up + down - reported;

  /// The engine restarts its counters when it replaces its runtime within one
  /// connection, so a smaller value is new traffic from zero.
  void count(int nextUp, int nextDown) {
    // Transitional states carry no statistics.
    if (nextUp == 0 && nextDown == 0) return;
    final restarted = nextUp < lastUp || nextDown < lastDown;
    up += restarted ? nextUp : nextUp - lastUp;
    down += restarted ? nextDown : nextDown - lastDown;
    lastUp = nextUp;
    lastDown = nextDown;
  }

  Map<String, Object?> toJson() => {
    'user': userId,
    'id': id,
    'last_up': lastUp,
    'last_down': lastDown,
    'up': up,
    'down': down,
    'reported': reported,
  };
}

/// Records each connection's traffic, uploads it for the website to deduct,
/// and disconnects when the account may no longer connect.
class UsageReporter {
  UsageReporter(
    this.account, {
    required this.readSnapshot,
    required this.stopConnection,
    required this.text,
    this.tickInterval = const Duration(seconds: 2),
    this.reportInterval = const Duration(seconds: 60),
    this.offlineGrace = const Duration(minutes: 10),
    DateTime Function()? now,
  }) : _now = now ?? DateTime.now;

  final AccountController account;

  /// The engine's current state, or null while it is not ready.
  final Future<EngineSnapshot?> Function() readSnapshot;

  /// Disconnects and shows why.
  final Future<void> Function(String reason) stopConnection;
  final UsageText text;
  final Duration tickInterval;
  final Duration reportInterval;

  /// How long a connection may go on while the website cannot be reached.
  final Duration offlineGrace;
  final DateTime Function() _now;

  static const _key = 'usage_sessions';
  static const _saveInterval = Duration(seconds: 10);
  static const _maxPending = 50;

  _Session? _active;
  final List<_Session> _pending = [];
  Future<void>? _loading;
  Future<void> _work = Future<void>.value();
  Timer? _timer;
  DateTime? _lastReport;
  DateTime? _lastSave;
  bool _ticking = false;

  void start() {
    _timer ??= Timer.periodic(tickInterval, (_) => unawaited(tick()));
  }

  void dispose() {
    _timer?.cancel();
    _timer = null;
  }

  Future<void> tick() async {
    if (_ticking) return;
    _ticking = true;
    try {
      await _serial(_tick);
    } on Object {
      // The next tick tries again.
    } finally {
      _ticking = false;
    }
  }

  /// Returns why a new connection may not start, or null.
  Future<String?> checkBeforeConnect() async {
    final signedOut = text('请先登录', 'Sign in first');
    if (account.user == null) return signedOut;
    await _serial(() async {
      await _load();
      await _send();
    });
    await account.refresh();
    final user = account.user;
    if (user == null) return signedOut;
    if (!user.plan.allowed) return planRefusal(text, user.plan.reason);
    if (_stale(user.checkedAt)) return _offlineMessage();
    return null;
  }

  /// Uploads what is left before the account signs out. What cannot be sent is
  /// kept for the next sign-in of the same user.
  Future<void> flush() => _serial(() async {
    await _load();
    _finish();
    await _send();
    await _save();
  });

  Future<void> _serial(Future<void> Function() job) {
    final next = _work.then((_) => job());
    _work = next.catchError((Object _) {});
    return next;
  }

  Future<void> _tick() async {
    if (!account.restored) return;
    await _load();
    final snapshot = await readSnapshot();
    if (snapshot == null) return;
    final over =
        snapshot.phase == ConnectionPhase.disconnected ||
        snapshot.phase == ConnectionPhase.error;
    final user = account.user;
    if (user == null) {
      // Using the connection needs a signed-in account.
      if (snapshot.isConnected) {
        await stopConnection(text('请先登录', 'Sign in first'));
      }
      return;
    }
    if (_active != null && _active!.userId != user.id) _finish();

    var ended = false;
    if (over) {
      ended = _finish();
    } else {
      if (_active == null && snapshot.isConnected) {
        _active = _Session(user.id, newOperationUuid());
        _lastReport = null;
      }
      _active?.count(snapshot.uploadedBytes, snapshot.downloadedBytes);
    }

    final active = _active;
    final remaining = user.plan.remainingBytes;
    final due =
        _lastReport == null ||
        _now().difference(_lastReport!) >= reportInterval;
    final usedUp =
        active != null &&
        remaining != null &&
        active.unreported > 0 &&
        active.unreported >= remaining;
    if (ended || (due && (active != null || _pending.isNotEmpty)) || usedUp) {
      await _send();
      await _save();
    } else if (active != null &&
        (_lastSave == null || _now().difference(_lastSave!) >= _saveInterval)) {
      await _save();
    }

    if (_active == null || !snapshot.isConnected) return;
    final current = account.user;
    if (current == null) {
      await stopConnection(text('登录已失效，请重新登录', 'Sign in again'));
    } else if (!current.plan.allowed) {
      await stopConnection(planRefusal(text, current.plan.reason));
    } else if (_stale(current.checkedAt)) {
      await stopConnection(_offlineMessage());
    }
  }

  bool _stale(DateTime? checkedAt) =>
      checkedAt == null || _now().difference(checkedAt) > offlineGrace;

  String _offlineMessage() => text(
    '长时间无法连接账号服务器，请检查网络后重试',
    'The account server has been unreachable for too long',
  );

  bool _finish() {
    final session = _active;
    if (session == null) return false;
    _active = null;
    if (session.up + session.down == 0) return false;
    _pending.add(session);
    if (_pending.length > _maxPending) _pending.removeAt(0);
    return true;
  }

  /// Totals are cumulative, so a report that is lost or repeated costs nothing.
  Future<void> _send() async {
    final userId = account.user?.id;
    if (userId == null) return;
    _lastReport = _now();
    final sessions = [
      for (final session in _pending)
        if (session.userId == userId) session,
      if (_active != null && _active!.userId == userId) _active!,
    ];
    for (final session in sessions) {
      final up = session.up;
      final down = session.down;
      try {
        final plan = await account.service.reportUsage(session.id, up, down);
        session.reported = up + down;
        _pending.remove(session);
        account.applyPlan(plan);
      } on AccountException catch (error) {
        if (error.code == 'session_conflict' || error.code == 'bad_request') {
          // The website will never accept this one.
          _pending.remove(session);
          if (identical(session, _active)) _active = null;
          continue;
        }
        account.handleFailure(error);
        return;
      } on Object {
        return;
      }
    }
  }

  Future<void> _load() => _loading ??= () async {
    final preferences = await SharedPreferences.getInstance();
    final saved = preferences.getString(_key);
    if (saved == null) return;
    try {
      final json = jsonDecode(saved) as Map<String, Object?>;
      final active = json['active'];
      if (active != null) {
        _active = _Session.fromJson(active as Map<String, Object?>);
      }
      for (final session in json['pending']! as List<Object?>) {
        _pending.add(_Session.fromJson(session! as Map<String, Object?>));
      }
    } on Object {
      await preferences.remove(_key);
    }
  }();

  Future<void> _save() async {
    _lastSave = _now();
    final preferences = await SharedPreferences.getInstance();
    if (_active == null && _pending.isEmpty) {
      await preferences.remove(_key);
      return;
    }
    await preferences.setString(
      _key,
      jsonEncode({
        'active': _active?.toJson(),
        'pending': [for (final session in _pending) session.toJson()],
      }),
    );
  }
}
