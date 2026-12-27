import 'package:flutter/material.dart';

/// The warm band behind the avatar on the sign-in and account pages.
class AccountCover extends StatelessWidget {
  const AccountCover({super.key});

  static const double height = 170;

  @override
  Widget build(BuildContext context) => const SizedBox(
    height: height,
    child: Stack(
      fit: StackFit.expand,
      children: [
        DecoratedBox(
          decoration: BoxDecoration(
            gradient: LinearGradient(
              colors: [Color(0xFF5C2200), Color(0xFFC2500C), Color(0xFFFF8A3D)],
              stops: [0, 0.6, 1],
            ),
          ),
        ),
        DecoratedBox(
          decoration: BoxDecoration(
            gradient: RadialGradient(
              center: Alignment(-0.6, 1.4),
              radius: 2,
              colors: [Color(0xFF7A4CC9), Color(0x007A4CC9)],
            ),
          ),
        ),
        DecoratedBox(
          decoration: BoxDecoration(
            gradient: RadialGradient(
              center: Alignment(0.6, -0.6),
              radius: 2,
              colors: [Color(0xFFFFC08A), Color(0x00FFC08A)],
            ),
          ),
        ),
      ],
    ),
  );
}

/// The round avatar: an initial, or an outline when nobody is signed in.
class AccountAvatar extends StatelessWidget {
  const AccountAvatar({required this.size, this.name, this.icon, super.key});

  final double size;
  final String? name;
  final IconData? icon;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final initial = name?.characters.firstOrNull;
    return Container(
      width: size,
      height: size,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        shape: BoxShape.circle,
        color: initial == null ? colors.surfaceContainerHigh : null,
        gradient: initial == null
            ? null
            : const LinearGradient(
                begin: Alignment.topLeft,
                end: Alignment.bottomRight,
                colors: [Color(0xFFFFB877), Color(0xFFC2500C)],
                stops: [0, 0.75],
              ),
        border: size > 60
            ? Border.all(
                color: Theme.of(context).scaffoldBackgroundColor,
                width: 5,
              )
            : null,
      ),
      child: initial == null
          ? Icon(icon, size: size * 0.4, color: colors.onSurfaceVariant)
          : Text(
              initial,
              style: TextStyle(
                color: Colors.white,
                fontSize: size * 0.36,
                fontWeight: FontWeight.w600,
              ),
            ),
    );
  }
}
