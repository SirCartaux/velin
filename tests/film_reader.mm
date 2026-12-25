// SPDX-License-Identifier: GPL-3.0-or-later
#include "film_reader.h"

#import <AVFoundation/AVFoundation.h>

FilmInfo readFilm(const QString& path, const std::function<void(const QImage&, double)>& visit) {
    FilmInfo info;
    @autoreleasepool {
        AVURLAsset* asset =
            [AVURLAsset URLAssetWithURL:[NSURL fileURLWithPath:path.toNSString()] options:nil];
        dispatch_semaphore_t loaded = dispatch_semaphore_create(0);
        [asset loadValuesAsynchronouslyForKeys:@[ @"tracks", @"duration" ]
                             completionHandler:^{
                               dispatch_semaphore_signal(loaded);
                             }];
        dispatch_semaphore_wait(loaded, DISPATCH_TIME_FOREVER);
        info.seconds = CMTimeGetSeconds(asset.duration);
        AVAssetTrack* video = nil;
        for (AVAssetTrack* track in asset.tracks) {
            if ([track.mediaType isEqualToString:AVMediaTypeAudio])
                ++info.sounds;
            else if ([track.mediaType isEqualToString:AVMediaTypeVideo])
                video = track;
        }
        AVAssetReader* reader = [AVAssetReader assetReaderWithAsset:asset error:nil];
        if (!video || !reader)
            return info;
        info.size = QSizeF::fromCGSize(video.naturalSize).toSize();
        AVAssetReaderTrackOutput* output = [AVAssetReaderTrackOutput
            assetReaderTrackOutputWithTrack:video
                             outputSettings:@{
                                 (NSString*)kCVPixelBufferPixelFormatTypeKey :
                                     @(kCVPixelFormatType_32BGRA)
                             }];
        [reader addOutput:output];
        [reader startReading];
        while (CMSampleBufferRef sample = [output copyNextSampleBuffer]) {
            @autoreleasepool {
                if (CVPixelBufferRef pixels = CMSampleBufferGetImageBuffer(sample)) {
                    CVPixelBufferLockBaseAddress(pixels, kCVPixelBufferLock_ReadOnly);
                    const QImage image(
                        static_cast<const uchar*>(CVPixelBufferGetBaseAddress(pixels)),
                        static_cast<int>(CVPixelBufferGetWidth(pixels)),
                        static_cast<int>(CVPixelBufferGetHeight(pixels)),
                        static_cast<qsizetype>(CVPixelBufferGetBytesPerRow(pixels)),
                        QImage::Format_RGB32);
                    visit(image,
                          CMTimeGetSeconds(CMSampleBufferGetPresentationTimeStamp(sample)));
                    CVPixelBufferUnlockBaseAddress(pixels, kCVPixelBufferLock_ReadOnly);
                }
                CFRelease(sample);
            }
        }
    }
    return info;
}
