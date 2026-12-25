// SPDX-License-Identifier: GPL-3.0-or-later
#include "Listen.h"

#import <AVFoundation/AVFoundation.h>

QString Listen::decode(const QString& path, std::vector<float>& mono) {
    @autoreleasepool {
        AVURLAsset* asset =
            [AVURLAsset URLAssetWithURL:[NSURL fileURLWithPath:path.toNSString()] options:nil];
        dispatch_semaphore_t loaded = dispatch_semaphore_create(0);
        __block AVAssetTrack* sound = nil;
        [asset loadTracksWithMediaType:AVMediaTypeAudio
                     completionHandler:^(NSArray<AVAssetTrack*>* tracks, NSError*) {
                       sound = tracks.firstObject;
                       dispatch_semaphore_signal(loaded);
                     }];
        dispatch_semaphore_wait(loaded, DISPATCH_TIME_FOREVER);
        if (!sound)
            return QStringLiteral("Diese Datei enthält keinen lesbaren Ton.");
        NSError* error = nil;
        AVAssetReader* reader = [AVAssetReader assetReaderWithAsset:asset error:&error];
        AVAssetReaderTrackOutput* output = [AVAssetReaderTrackOutput
            assetReaderTrackOutputWithTrack:sound
                             outputSettings:@{
                                 AVFormatIDKey : @(kAudioFormatLinearPCM),
                                 AVSampleRateKey : @(rate),
                                 AVNumberOfChannelsKey : @1,
                                 AVLinearPCMBitDepthKey : @32,
                                 AVLinearPCMIsFloatKey : @YES,
                                 AVLinearPCMIsBigEndianKey : @NO,
                                 AVLinearPCMIsNonInterleaved : @NO
                             }];
        if (!reader || ![reader canAddOutput:output])
            return QStringLiteral("Diese Datei lässt sich nicht lesen.");
        [reader addOutput:output];
        if (![reader startReading])
            return QStringLiteral("Diese Datei lässt sich nicht lesen.");
        constexpr auto most = static_cast<std::size_t>(rate * limit);
        while (CMSampleBufferRef sample = [output copyNextSampleBuffer]) {
            if (CMBlockBufferRef block = CMSampleBufferGetDataBuffer(sample)) {
                const auto bytes = CMBlockBufferGetDataLength(block);
                const auto old = mono.size();
                mono.resize(old + bytes / sizeof(float));
                CMBlockBufferCopyDataBytes(block, 0, (mono.size() - old) * sizeof(float),
                                           mono.data() + old);
            }
            CFRelease(sample);
            if (mono.size() > most) {
                [reader cancelReading];
                return QStringLiteral("Die Aufnahme ist länger als zehn Minuten. Kürze sie "
                                      "zuerst auf die Melodie.");
            }
        }
        if (reader.status == AVAssetReaderStatusFailed)
            return QStringLiteral("Die Datei ist beschädigt, der Ton bricht ab.");
        return {};
    }
}
