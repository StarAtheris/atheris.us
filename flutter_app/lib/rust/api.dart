class SegmentProgress {
  SegmentProgress({
    required this.segmentIndex,
    required this.downloadedBytes,
    required this.totalBytes,
  });

  final int segmentIndex;
  final int downloadedBytes;
  final int totalBytes;
}

class DownloadProgress {
  DownloadProgress({
    required this.trackId,
    required this.percent,
    required this.segments,
  });

  final String trackId;
  final double percent;
  final List<SegmentProgress> segments;
}

class DownloadResult {
  DownloadResult({required this.message});

  final String message;
}
