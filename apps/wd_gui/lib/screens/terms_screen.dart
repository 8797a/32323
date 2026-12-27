import 'package:flutter/material.dart';

import '../core/cloudflare_terms.dart';

/// The Cloudflare application terms, in English, readable inside the app and
/// before any connection exists.
class TermsScreen extends StatelessWidget {
  const TermsScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final paragraphs = kCloudflareApplicationTerms.trim().split('\n\n');
    return Scaffold(
      appBar: AppBar(title: const Text('Application Terms of Service')),
      body: SelectionArea(
        child: ListView.builder(
          padding: const EdgeInsets.fromLTRB(24, 16, 24, 32),
          itemCount: paragraphs.length,
          itemBuilder: (context, i) => Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 680),
              child: Container(
                width: double.infinity,
                padding: const EdgeInsets.only(bottom: 12),
                child: Text(paragraphs[i]),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
