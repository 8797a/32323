/// Plan and traffic as the website reports them. The client sets no limit of
/// its own.
class PlanState {
  const PlanState({
    required this.allowed,
    this.reason,
    this.active = false,
    this.planName = '',
    this.expiresAt,
    this.totalBytes = 0,
    this.remainingBytes,
    this.dailyLimitBytes = 0,
    this.dailyUsedBytes = 0,
  });

  factory PlanState.fromJson(Map<String, Object?> json) {
    final plan = json['plan'] is Map
        ? (json['plan']! as Map).cast<String, Object?>()
        : const <String, Object?>{};
    int number(Object? value) => value is num ? value.toInt() : 0;
    final expire = plan['expire_at'];
    final remaining = plan['remaining_bytes'];
    return PlanState(
      allowed: json['allowed'] == true,
      reason: json['reason'] as String?,
      active: plan['active'] == true,
      planName: plan['name'] as String? ?? '',
      expiresAt: expire is String ? DateTime.tryParse(expire) : null,
      totalBytes: number(plan['total_bytes']),
      remainingBytes: remaining is num ? remaining.toInt() : null,
      dailyLimitBytes: number(plan['daily_limit_bytes']),
      dailyUsedBytes: number(plan['daily_used_bytes']),
    );
  }

  final bool allowed;

  /// banned, unbound, no_plan, total_exhausted or daily_exhausted.
  final String? reason;
  final bool active;
  final String planName;

  /// Null means the plan does not expire.
  final DateTime? expiresAt;

  /// Zero means unlimited.
  final int totalBytes;

  /// Null means unlimited.
  final int? remainingBytes;

  /// Zero means unlimited.
  final int dailyLimitBytes;
  final int dailyUsedBytes;

  Map<String, Object?> toJson() => {
    'allowed': allowed,
    'reason': reason,
    'plan': {
      'active': active,
      'name': planName,
      'expire_at': expiresAt?.toIso8601String(),
      'total_bytes': totalBytes,
      'remaining_bytes': remainingBytes,
      'daily_limit_bytes': dailyLimitBytes,
      'daily_used_bytes': dailyUsedBytes,
    },
  };
}

class AccountDevice {
  const AccountDevice({
    required this.platform,
    required this.name,
    this.lastSeenAt,
    this.current = false,
  });

  factory AccountDevice.fromJson(Map<String, Object?> json) => AccountDevice(
    platform: json['platform'] as String? ?? '',
    name: json['name'] as String? ?? '',
    lastSeenAt: json['last_seen_at'] as String?,
    current: json['current'] == true,
  );

  final String platform;
  final String name;
  final String? lastSeenAt;
  final bool current;

  Map<String, Object?> toJson() => {
    'platform': platform,
    'name': name,
    'last_seen_at': lastSeenAt,
    'current': current,
  };
}

/// The signed-in user.
class UserAccount {
  const UserAccount({
    required this.id,
    required this.email,
    required this.plan,
    this.devices = const <AccountDevice>[],
    this.checkedAt,
  });

  factory UserAccount.fromJson(Map<String, Object?> json) {
    final checked = json['checked_at'];
    final devices = json['devices'];
    return UserAccount(
      id: '${json['id'] ?? ''}',
      email: json['email'] as String? ?? '',
      plan: PlanState.fromJson(json),
      devices: [
        if (devices is List)
          for (final device in devices)
            if (device is Map)
              AccountDevice.fromJson(device.cast<String, Object?>()),
      ],
      checkedAt: checked is String ? DateTime.tryParse(checked) : null,
    );
  }

  final String id;
  final String email;
  final PlanState plan;
  final List<AccountDevice> devices;

  /// When the website last confirmed [plan].
  final DateTime? checkedAt;

  String get name => email.split('@').first;

  UserAccount withPlan(PlanState plan, DateTime checkedAt) => UserAccount(
    id: id,
    email: email,
    plan: plan,
    devices: devices,
    checkedAt: checkedAt,
  );

  Map<String, Object?> toJson() => {
    'id': id,
    'email': email,
    'devices': [for (final device in devices) device.toJson()],
    'checked_at': checkedAt?.toIso8601String(),
    ...plan.toJson(),
  };
}
