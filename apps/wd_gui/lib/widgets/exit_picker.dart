import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:lucide_icons_flutter/lucide_icons.dart';

import '../core/app_strings.dart';
import '../core/chain_strings.dart';
import '../core/country_strings.dart';
import '../core/proton_strings.dart';
import '../core/wd_motion.dart';
import '../models/app_models.dart';
import '../state/app_controller.dart';
import '../state/exit_choice.dart';
import '../state/exit_region_sources.dart';
import 'chain_source_picker.dart';
import 'common.dart';
import 'country_flag.dart';
import 'exit_choice_tile.dart';
import 'exit_region.dart';
import 'tv_text_input.dart';
import 'wd_dialog.dart';

/// Traffic leaves through WARP itself, or through a node reached by WARP.
enum _Side { warp, chain }

/// Whether the connected engine offers any exit besides the default one.
bool exitPickerAvailable(EngineCapabilities? capabilities) =>
    capabilities != null &&
    (capabilities.exitRegion ||
        ChainSource.values.any(
          (source) => ChainSourcePicker.available(capabilities, source),
        ));

/// Opens the exit picker: a sheet on phones, a dialog elsewhere. One tap
/// applies a choice through [applyExitChoice]; adding configurations,
/// pinning servers and managing sources stay on the full editors.
/// [onOpenChainProxy] lets the shell open the chain editor in its own section.
Future<void> showExitPicker(
  BuildContext context,
  AppController app, {
  VoidCallback? onOpenChainProxy,
}) async {
  if (!exitPickerAvailable(app.engineCapabilities)) return;
  final strings = app.strings;
  final useSheet = MediaQuery.sizeOf(context).width < 600;
  final Object? pick;
  if (useSheet) {
    pick = await showModalBottomSheet<Object>(
      context: context,
      useSafeArea: true,
      isScrollControlled: true,
      showDragHandle: true,
      sheetAnimationStyle: WDMotion.reduced(context)
          ? AnimationStyle.noAnimation
          : null,
      builder: (_) => _ExitPicker(app: app, inSheet: true),
    );
  } else {
    pick = await showDialog<Object>(
      context: context,
      builder: (dialogContext) => WDDialog(
        icon: LucideIcons.mapPin,
        title: strings.get('region_mode'),
        width: 540,
        scrollable: false,
        content: _ExitPicker(app: app, inSheet: false),
        actions: [
          TextButton(
            key: const ValueKey('exit-picker-close'),
            onPressed: () => Navigator.of(dialogContext).pop(),
            child: Text(strings.get('close')),
          ),
        ],
      ),
    );
  }
  if (!context.mounted) return;
  switch (pick) {
    case final ExitChoice choice:
      await applyExitChoice(context, app, choice);
  }
}

class _ExitPicker extends StatefulWidget {
  const _ExitPicker({
    required this.app,
    required this.inSheet,
    this.embedded = false,
    this.onOpenChainProxy,
  });

  final AppController app;
  final bool inSheet;
  final bool embedded;
  final VoidCallback? onOpenChainProxy;

  @override
  State<_ExitPicker> createState() => _ExitPickerState();
}

class _ExitPickerState extends State<_ExitPicker> {
  AppController get app => widget.app;
  late final _sources = ExitRegionSources(app, app.activeProfile.id);
  final _search = TextEditingController();
  late _Side _side = app.activeProfile.chainEnabled ? _Side.chain : _Side.warp;

  /// The VPN Gate country whose nodes are unfolded under its row.
  String? _openCountry;
  var _gateNodes = <VpnGateServer>[];
  var _gateOffset = 0;
  var _gateMore = false;
  var _gateLoading = false;
  var _gateListFailed = false;
  var _gateListRequest = 0;
  var _gateWasRefreshing = false;

  /// The node whose configuration is being downloaded before it is pinned.
  VpnGateServer? _preparing;
  String? _prepareError;

  bool get _regionSupported => app.engineCapabilities?.exitRegion == true;
  bool _available(ChainSource source) =>
      ChainSourcePicker.available(app.engineCapabilities, source);

  @override
  void initState() {
    super.initState();
    _sources.addListener(_sourcesChanged);
    unawaited(_sources.load());
  }

  void _sourcesChanged() {
    setState(() {});
    // A new catalogue replaces node configurations; read the open list again.
    final refreshed = _gateWasRefreshing && !_sources.refreshing;
    _gateWasRefreshing = _sources.refreshing;
    if (refreshed && _openCountry != null) unawaited(_loadNodes());
  }

  void _toggleCountry(String code) {
    final open = _openCountry == code ? null : code;
    setState(() {
      _openCountry = open;
      _gateNodes = [];
      _prepareError = null;
    });
    if (open != null) unawaited(_loadNodes());
  }

  /// Reads the open country's nodes that passed a test in the last day, the
  /// same ones its row counts. The Engine lists those first.
  Future<void> _loadNodes({bool more = false}) async {
    final code = _openCountry;
    if (code == null) return;
    final request = ++_gateListRequest;
    final offset = more ? _gateOffset : 0;
    setState(() {
      _gateLoading = true;
      _gateListFailed = false;
    });
    try {
      final directory = await app.listVpnGate(
        countryCode: code,
        offset: offset,
        limit: 100,
      );
      if (!mounted || request != _gateListRequest) return;
      final now = DateTime.now();
      bool verified(VpnGateServer server) {
        final pool = server.pool;
        final checked = pool?.checkedAt;
        return server.unsupportedReason == null &&
            pool != null &&
            pool.inPool &&
            pool.vpnStatus == VpnGateProbeStatus.verified &&
            checked != null &&
            now.difference(checked) <= const Duration(days: 1);
      }

      final nodes = more ? [..._gateNodes] : <VpnGateServer>[];
      final addresses = {for (final node in nodes) node.ip};
      for (final server in directory.servers) {
        if (verified(server) && addresses.add(server.ip)) nodes.add(server);
      }
      setState(() {
        _gateNodes = nodes;
        _gateOffset = offset + directory.servers.length;
        _gateMore =
            directory.servers.isNotEmpty &&
            _gateOffset < directory.total &&
            directory.servers.last.pool?.vpnStatus ==
                VpnGateProbeStatus.verified;
        _gateLoading = false;
      });
    } on Object {
      if (!mounted || request != _gateListRequest) return;
      setState(() {
        _gateLoading = false;
        _gateListFailed = true;
      });
    }
  }

  Future<void> _nodeAction(
    String action,
    String operation,
    VpnGateServer server,
  ) => app.vpnGateNode(
    VpnGateNodeRequest(
      operationId: operation,
      action: action,
      serverId: server.id,
      configSha256: server.configSha256,
    ),
  );

  /// A pinned node needs its configuration downloaded and checked before it
  /// can be saved.
  Future<void> _pinNode(VpnGateServer server) async {
    if (_preparing != null) return;
    final account = app.activeProfile.id;
    final intent = app.connectionIntent;
    final operation = app.newVpnGateOperationId();
    setState(() {
      _preparing = server;
      _prepareError = null;
    });
    try {
      await _nodeAction('prepare', operation, server);
      while (true) {
        if (!mounted ||
            account != app.activeProfile.id ||
            intent != app.connectionIntent) {
          await _nodeAction('cancel', operation, server);
          return;
        }
        final progress = (await app.listVpnGate(
          statusOnly: true,
          limit: 1,
        )).nodeProgress;
        if (progress.operationId != operation) {
          throw StateError('The node operation was replaced.');
        }
        if (progress.stage == 'complete') break;
        if (progress.stage == 'cancelled') return;
        if (progress.stage == 'failed') {
          throw StateError(progress.error ?? 'Node preparation failed.');
        }
        await Future<void>.delayed(const Duration(milliseconds: 400));
      }
      if (!mounted) return;
      final choice = ChainExit.gate(
        VpnGateSettings(
          enabled: true,
          serverId: server.id,
          configSha256: server.configSha256,
        ),
      );
      if (!widget.embedded) {
        _pick(choice);
        return;
      }
      if (await applyExitChoice(context, app, choice)) {
        // Names the pinned node on the row above the countries.
        if (mounted) await _sources.readGate();
      } else {
        await _nodeAction('release', app.newVpnGateOperationId(), server);
      }
    } on Object {
      if (mounted) {
        setState(() => _prepareError = app.strings.get('gate_prepare_error'));
      }
    } finally {
      if (mounted) setState(() => _preparing = null);
    }
  }

  @override
  void dispose() {
    _sources.removeListener(_sourcesChanged);
    _sources.dispose();
    _search.dispose();
    super.dispose();
  }

  void _pick(ExitChoice choice) {
    if (!widget.embedded) {
      Navigator.of(context).pop<Object>(choice);
      return;
    }
    unawaited(applyExitChoice(context, app, choice));
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: app,
    builder: (context, _) => _sized(
      widget.embedded
          // Centres a column of at most 680 inside the full-width page.
          ? LayoutBuilder(
              builder: (context, constraints) => _exits(
                context,
                math.max(20, (constraints.maxWidth - 680) / 2),
              ),
            )
          : _exits(context, 0),
    ),
  );

  Widget _exits(BuildContext context, double gutter) {
    final s = app.strings;
    final theme = Theme.of(context);
    final locked = app.networkShortcutsLocked;
    final warp = _side == _Side.warp;
    final largeText = MediaQuery.textScalerOf(context).scale(1) > 1.3;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (widget.inSheet)
          Padding(
            padding: const EdgeInsets.only(bottom: 12),
            child: Semantics(
              header: true,
              child: Text(
                s.get('region_mode'),
                style: theme.textTheme.titleLarge,
              ),
            ),
          ),
        Padding(
          padding: EdgeInsets.symmetric(horizontal: gutter),
          child: SegmentedButton<_Side>(
            key: const ValueKey('exit-picker-side'),
            showSelectedIcon: false,
            segments: [
              ButtonSegment(
                value: _Side.warp,
                icon: largeText ? null : const Icon(LucideIcons.cloud, size: 18),
                label: const Text('WD', key: ValueKey('exit-side-warp')),
              ),
              ButtonSegment(
                value: _Side.chain,
                icon: largeText ? null : const Icon(LucideIcons.link, size: 18),
                label: Text(
                  s.chain('title'),
                  key: const ValueKey('exit-side-chain'),
                ),
              ),
            ],
            selected: {_side},
            onSelectionChanged: (selection) => setState(() {
              _side = selection.first;
              _search.clear();
            }),
          ),
        ),
        // Tile fills and borders paint on the nearest Material. This one is
        // as large as the list, so scrolled rows cannot cover the side picker.
        Expanded(
          child: Material(
            type: MaterialType.transparency,
            child: ListView(
              // Each side keeps its own scroll position.
              key: PageStorageKey<_Side>(_side),
              padding: EdgeInsets.fromLTRB(gutter, 12, gutter, 8),
              children: [
                if (locked)
                  Padding(
                    padding: const EdgeInsets.fromLTRB(8, 0, 8, 4),
                    child: HintText(
                      s.get('region_locked'),
                      key: const ValueKey('exit-picker-locked'),
                    ),
                  )
                else
                  // While a connection is starting the engine defers settings,
                  // so the hint above replaces any promise about timing.
                  Padding(
                    padding: const EdgeInsets.fromLTRB(8, 0, 8, 4),
                    child: Text(
                      s.get(
                        !app.snapshot.isConnected
                            ? 'region_switch_idle'
                            : warp && _regionSupported
                            ? 'region_switch_connected'
                            : 'exit_switch_connected',
                      ),
                      key: const ValueKey('exit-picker-note'),
                      style: theme.textTheme.bodySmall?.copyWith(
                        color: theme.colorScheme.onSurfaceVariant,
                      ),
                    ),
                  ),
                ...warp ? _warpRows(s, locked) : _chainRows(s, locked),
              ],
            ),
          ),
        ),
      ],
    );
  }

  /// A fixed height keeps both sides in place under the finger.
  Widget _sized(Widget body) {
    final height = MediaQuery.sizeOf(context).height;
    if (widget.embedded) {
      return SizedBox(width: double.maxFinite, child: body);
    }
    if (widget.inSheet) {
      return SafeArea(
        top: false,
        child: SizedBox(
          height: height * 0.78,
          child: Padding(
            padding: const EdgeInsets.fromLTRB(20, 0, 20, 8),
            child: body,
          ),
        ),
      );
    }
    return SizedBox(
      height: (height * 0.64).clamp(280.0, 600.0),
      width: double.maxFinite,
      child: body,
    );
  }

  /// The name of a list, or of a whole [section] with lists of its own.
  Widget _heading(String text, {Widget? trailing, bool section = false}) =>
      Padding(
        padding: EdgeInsetsDirectional.fromSTEB(8, section ? 16 : 12, 0, 0),
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 32),
          child: Row(
            children: [
              Expanded(
                child: Semantics(
                  header: true,
                  child: Text(
                    text,
                    style: section
                        ? Theme.of(context).textTheme.titleMedium
                        : Theme.of(context).textTheme.titleSmall?.copyWith(
                            color: Theme.of(
                              context,
                            ).colorScheme.onSurfaceVariant,
                          ),
                  ),
                ),
              ),
              ?trailing,
            ],
          ),
        ),
      );

  /// Refreshes the VPN Gate list, which both sides read.
  Widget _refresh(AppStrings s) => _sources.refreshing
      ? const Padding(
          padding: EdgeInsets.all(12),
          child: SizedBox.square(
            dimension: 18,
            child: CircularProgressIndicator(strokeWidth: 2),
          ),
        )
      : IconButton(
          key: const ValueKey('exit-gate-refresh'),
          tooltip: "VPN Gate · ${s.get('gate_refresh')}",
          icon: const Icon(LucideIcons.refreshCw, size: 18),
          onPressed: () => _sources.readGate(refresh: true),
        );

  Widget _download(AppStrings s) => LinkRow(
    key: const ValueKey('exit-gate-download'),
    icon: LucideIcons.download,
    title: s.get('region_get_gate'),
    subtitle: _sources.gateFailed ? s.get('gate_fetch_error') : 'VPN Gate',
    details: _sources.refreshing
        ? const Padding(
            padding: EdgeInsets.only(top: 6),
            child: LinearProgressIndicator(),
          )
        : null,
    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 12),
    onTap: _sources.refreshing ? null : () => _sources.readGate(refresh: true),
  );

  Widget _searchField(AppStrings s) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 4),
    child: tvTextFormField(
      key: const ValueKey('exit-picker-search'),
      controller: _search,
      onChanged: (_) => setState(() {}),
      decoration: InputDecoration(
        isDense: true,
        prefixIcon: const Icon(LucideIcons.search, size: 18),
        // Exit pages speak of regions only; other pages share this string.
        hintText: s
            .get('geo_search')
            .replaceFirst('国家/', '')
            .replaceFirst('國家／', ''),
      ),
    ),
  );

  Widget _nothing(String text) =>
      Padding(padding: const EdgeInsets.all(8), child: HintText(text));

  /// Most tested servers first, with the exit in use on top so it never has
  /// to be searched for.
  List<String> _listed(AppStrings s, Map<String, int> counts, String? inUse) {
    final ranked = ExitRegionSources.rankCountries(
      s,
      counts,
      query: _search.text,
    );
    if (inUse == null || _search.text.trim().isNotEmpty) return ranked;
    return [inUse, ...ranked.where((code) => code != inUse)];
  }

  List<Widget> _warpRows(AppStrings s, bool locked) {
    final profile = app.activeProfile;
    final mode = exitMode(profile);
    final target = mode == ExitMode.smart ? profile.exitRegion!.country : null;
    final counts = _sources.totals();

    Widget country(String code, {required String keyPrefix}) {
      final available = (counts[code] ?? 0) > 0;
      return ExitChoiceTile(
        key: ValueKey('$keyPrefix-$code'),
        leading: CountryFlag(
          countryCode: code,
          enabled: !locked && available || code == target,
        ),
        title: s.countryName(code),
        value: available ? null : s.get('region_none_now'),
        selected: code == target,
        onTap: locked || !available || code == target
            ? null
            : () => _pick(RegionExit(ExitRegionSettings(country: code))),
      );
    }

    final setUp = profile.exitRegion != null || _sources.setupComplete;
    final rows = <Widget>[
      const SizedBox(height: 8),
      ExitChoiceCard(
        key: const ValueKey('exit-default'),
        icon: LucideIcons.globe,
        title: s.get('region_mode_off'),
        subtitle: s.get('region_default_hint'),
        selected: mode == ExitMode.automatic,
        onTap: locked || mode == ExitMode.automatic
            ? null
            : () => _pick(const DefaultExit()),
      ),
    ];
    if (!_regionSupported) return rows;
    if (mode == ExitMode.manual) {
      rows
        ..add(const SizedBox(height: 8))
        ..add(
          ExitChoiceCard(
            key: const ValueKey('exit-region-manual'),
            icon: LucideIcons.server,
            title: regionLabel(s, profile.exitRegion),
            selected: true,
            onTap: null,
          ),
        );
    }
    // The regions are a section of their own.
    rows.add(
      _heading(
        s.get('region_choose'),
        trailing: setUp ? _refresh(s) : null,
        section: true,
      ),
    );
    if (!setUp) {
      return rows
        ..add(_nothing(s.get('region_setup')))
        ..addAll([
          if (_sources.loading)
            const LinearProgressIndicator()
          else
            _download(s),
        ]);
    }
    final recent = _search.text.isEmpty
        ? app.recentRegions.where((code) => code != target).take(5).toList()
        : const <String>[];
    // Above the lists it filters, so typing never moves it.
    if (counts.length > 8) rows.add(_searchField(s));
    if (recent.isNotEmpty) {
      rows
        ..add(_heading(s.get('region_recent')))
        ..addAll([
          for (final code in recent) country(code, keyPrefix: 'exit-recent'),
        ])
        ..add(_heading(s.get('region_all')));
    }
    final listed = _listed(
      s,
      counts,
      target,
    ).where((code) => !recent.contains(code)).toList();
    if (_sources.loading) {
      rows.add(const LinearProgressIndicator());
    } else if (listed.isEmpty && recent.isEmpty) {
      rows.add(
        _nothing(
          s.get(
            _sources.gateFailed
                ? 'gate_fetch_error'
                : _search.text.isEmpty
                ? 'region_no_nodes'
                : 'gate_empty',
          ),
        ),
      );
    }
    return rows..addAll([
      for (final code in listed) country(code, keyPrefix: 'exit-region'),
    ]);
  }

  List<Widget> _chainRows(AppStrings s, bool locked) {
    final profile = app.activeProfile;
    final chained = exitMode(profile) == ExitMode.chain;
    return [
      if (_available(ChainSource.vpnGate)) ..._gateRows(s, chained, locked),
    ];
  }

  List<Widget> _gateRows(AppStrings s, bool chained, bool locked) {
    final profile = app.activeProfile;
    final gate = profile.vpnGate;
    final active = chained && profile.chainSource == ChainSource.vpnGate;
    final countries = app.engineCapabilities?.vpnGateCountry == true;
    final counts = countries ? _sources.gateCountries : const <String, int>{};
    final inUse = active && gate.country.isNotEmpty ? gate.country : null;
    final node = _sources.savedServer?.matches(gate) == true
        ? _sources.savedServer
        : null;
    final downloaded = _sources.gateDownloaded;
    final pinnable = app.engineCapabilities?.vpnGatePoolFavorites == true;
    final blocked =
        node?.requiresUdp == true && profile.dataPlane == DataPlaneMode.l4Proxy;
    return [
      _heading('VPN Gate', trailing: downloaded ? _refresh(s) : null),
      if (gate.hasSelection)
        ExitChoiceTile(
          key: const ValueKey('exit-gate-node'),
          leading: CountryFlag(
            countryCode: node?.countryCode,
            enabled: !locked && !blocked || active,
          ),
          title: node == null
              ? s.get('gate_saved_server')
              : '${node.countryCode ?? '—'} · ${node.ip}',
          subtitle: [
            s.get('region_mode_manual'),
            if (blocked) s.chain('requires_connect_ip'),
          ].join(' · '),
          selected: active,
          onTap: locked || blocked || active
              ? null
              : () => _pick(ChainExit.gate(gate.copyWith(enabled: true))),
        ),
      if (_sources.loading)
        const LinearProgressIndicator()
      else if (!downloaded)
        _download(s)
      else ...[
        if (_sources.gateFailed) _nothing(s.get('gate_fetch_error')),
        if (counts.length > 8) _searchField(s),
        for (final code in _listed(s, counts, inUse)) ...[
          ExitChoiceTile(
            key: ValueKey('exit-gate-$code'),
            leading: CountryFlag(
              countryCode: code,
              enabled: !locked || code == inUse,
            ),
            title: s.countryName(code),
            value: counts[code] == null
                ? s.get('region_none_now')
                : s
                      .get('exit_nodes_count')
                      .replaceAll('{n}', '${counts[code]}'),
            selected: code == inUse,
            onTap: pinnable
                ? () => _toggleCountry(code)
                : locked || code == inUse
                ? null
                : () => _pick(
                    ChainExit.gate(
                      VpnGateSettings(enabled: true, country: code),
                    ),
                  ),
          ),
          if (pinnable && _openCountry == code)
            Padding(
              padding: const EdgeInsetsDirectional.only(start: 32),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: _nodeRows(s, code, code == inUse, active, locked),
              ),
            ),
        ],
      ],
    ];
  }

  /// The choices under an unfolded country: any of its nodes, or one of them.
  List<Widget> _nodeRows(
    AppStrings s,
    String code,
    bool countryInUse,
    bool active,
    bool locked,
  ) {
    final profile = app.activeProfile;
    return [
      ExitChoiceTile(
        key: ValueKey('exit-gate-any-$code'),
        title: s.proton('automatic_server'),
        selected: countryInUse,
        onTap: locked || countryInUse || _preparing != null
            ? null
            : () => _pick(
                ChainExit.gate(
                  VpnGateSettings(enabled: true, country: code),
                ),
              ),
      ),
      if (_prepareError case final error?) _nothing(error),
      for (final server in _gateNodes)
        _nodeTile(s, server, profile, active, locked),
      if (_gateLoading)
        const LinearProgressIndicator()
      else if (_gateListFailed)
        ExitLinkTile(
          title: s.get('gate_fetch_error'),
          value: s.get('retry'),
          icon: LucideIcons.refreshCw,
          onTap: () => _loadNodes(),
        )
      else if (_gateMore)
        ExitLinkTile(
          key: const ValueKey('exit-gate-more'),
          title: s.get('gate_next'),
          icon: LucideIcons.chevronDown,
          onTap: () => _loadNodes(more: true),
        )
      else if (_gateNodes.isEmpty)
        _nothing(s.get('region_no_nodes')),
    ];
  }

  Widget _nodeTile(
    AppStrings s,
    VpnGateServer server,
    WDProfile profile,
    bool active,
    bool locked,
  ) {
    final selected = active && server.matches(profile.vpnGate);
    final blocked =
        server.requiresUdp && profile.dataPlane == DataPlaneMode.l4Proxy;
    final preparing = _preparing == server;
    final latency = server.pool?.httpsMs;
    final speed = server.speedBps;
    return ExitChoiceTile(
      key: ValueKey('exit-gate-server-${server.id}-${server.configSha256}'),
      leading: preparing
          ? const SizedBox.square(
              dimension: 16,
              child: CircularProgressIndicator(strokeWidth: 2),
            )
          : const Icon(LucideIcons.server, size: 16),
      title: server.ip,
      subtitle: preparing
          ? s.get('gate_preparing')
          : [
              ?server.protocol?.toUpperCase(),
              if (latency != null) '$latency ms',
              if (speed != null && speed > 0)
                '${(speed / 1000000).toStringAsFixed(1)} Mbps',
              if (blocked) s.chain('requires_connect_ip'),
            ].join(' · '),
      selected: selected,
      onTap: locked || blocked || selected || _preparing != null
          ? null
          : () => unawaited(_pinNode(server)),
    );
  }
}

/// Embeds the exit chooser as a full page inside the Exit section.
class ExitPickerPage extends StatelessWidget {
  const ExitPickerPage({required this.app, this.onOpenChainProxy, super.key});

  final AppController app;
  final VoidCallback? onOpenChainProxy;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: app,
      builder: (context, _) => _ExitPicker(
        app: app,
        inSheet: false,
        embedded: true,
        onOpenChainProxy: onOpenChainProxy,
      ),
    );
  }
}
