// SPDX-License-Identifier: GPL-3.0-or-later
#include "Film.h"

#import <AVFoundation/AVFoundation.h>
#import <VideoToolbox/VideoToolbox.h>

#include <QFileInfo>
#include <QTemporaryDir>
#include <array>
#include <deque>
#include <filesystem>

namespace {
constexpr int hertz = 48000;
constexpr uint32_t block = hertz / Film::rate;
static_assert(block * Film::rate == hertz);

bool sound(AVAssetWriterInput* input, CMAudioFormatDescriptionRef format, const float* samples,
           uint32_t count, int64_t at) {
    const size_t bytes = count * 2 * sizeof(float);
    CMBlockBufferRef data = nullptr;
    if (CMBlockBufferCreateWithMemoryBlock(nullptr, nullptr, bytes, nullptr, nullptr, 0, bytes,
                                           kCMBlockBufferAssureMemoryNowFlag, &data) != noErr)
        return false;
    CMSampleBufferRef buffer = nullptr;
    const bool made = CMBlockBufferReplaceDataBytes(samples, data, 0, bytes) == noErr &&
                      CMAudioSampleBufferCreateReadyWithPacketDescriptions(
                          nullptr, data, format, count, CMTimeMake(at, hertz), nullptr,
                          &buffer) == noErr;
    const bool good = made && [input appendSampleBuffer:buffer];
    if (buffer)
        CFRelease(buffer);
    CFRelease(data);
    return good;
}
bool picture(AVAssetWriterInputPixelBufferAdaptor* target, Film::Camera& camera, double place,
             int64_t frame) {
    CVPixelBufferRef pixels = nullptr;
    if (CVPixelBufferPoolCreatePixelBuffer(nullptr, target.pixelBufferPool, &pixels) !=
        kCVReturnSuccess)
        return false;
    CVPixelBufferLockBaseAddress(pixels, 0);
    {
        QImage image(static_cast<uchar*>(CVPixelBufferGetBaseAddress(pixels)),
                     Film::format.width(), Film::format.height(),
                     static_cast<qsizetype>(CVPixelBufferGetBytesPerRow(pixels)),
                     QImage::Format_RGB32);
        camera.paint(image, place, 1. / Film::rate);
    }
    CVPixelBufferUnlockBaseAddress(pixels, 0);
    const bool good = [target appendPixelBuffer:pixels
                           withPresentationTime:CMTimeMake(frame, Film::rate)];
    CVPixelBufferRelease(pixels);
    return good;
}
}  // namespace

QString Film::problem() {
    CFArrayRef list = nullptr;
    bool found = false;
    if (VTCopyVideoEncoderList(nullptr, &list) == noErr && list) {
        for (NSDictionary* own in (__bridge NSArray*)list)
            found |= [own[(__bridge NSString*)kVTVideoEncoderList_CodecType] unsignedIntValue] ==
                     kCMVideoCodecType_H264;
        CFRelease(list);
    }
    return found ? QString()
                 : QStringLiteral("Auf diesem Mac fehlt der Baustein für H.264-Videos. Ton und "
                                  "Seiten lassen sich weiterhin einzeln exportieren.");
}
/// Was das System als Ursache nennt.
static QString reason(AVAssetWriter* writer) {
    NSError* error = writer.error;
    return error ? QStringLiteral(" %1 (%2)")
                       .arg(QString::fromNSString(error.localizedDescription))
                       .arg(error.code)
                 : QString();
}
QString Film::save(const QString& path, Reel reel, VelinPlayer* player,
                   const std::function<bool(int)>& go) {
    const auto whole = velin_player_remaining(player);
    if (whole == 0 || reel.rows.isEmpty() || reel.tiles.isEmpty())
        return QStringLiteral("Keine spielbaren Noten.");
    const auto broken = QStringLiteral("Fehler beim Schreiben des Videos.");
    // Erst die fertige Datei tritt an die Stelle einer vorhandenen.
    const QTemporaryDir folder(QFileInfo(path).absolutePath() + QStringLiteral("/.velin-XXXXXX"));
    if (!folder.isValid())
        return folder.errorString();
    const auto draft = folder.filePath(QStringLiteral("film.mp4"));
    @autoreleasepool {
        NSError* error = nil;
        AVAssetWriter* writer =
            [AVAssetWriter assetWriterWithURL:[NSURL fileURLWithPath:draft.toNSString()]
                                     fileType:AVFileTypeMPEG4
                                        error:&error];
        if (!writer)
            return broken;
        writer.shouldOptimizeForNetworkUse = YES;
        AVAssetWriterInput* video = [AVAssetWriterInput
            assetWriterInputWithMediaType:AVMediaTypeVideo
                           outputSettings:@{
                               AVVideoCodecKey : AVVideoCodecTypeH264,
                               AVVideoWidthKey : @(format.width()),
                               AVVideoHeightKey : @(format.height()),
                               AVVideoColorPropertiesKey : @{
                                   AVVideoColorPrimariesKey : AVVideoColorPrimaries_ITU_R_709_2,
                                   AVVideoTransferFunctionKey :
                                       AVVideoTransferFunction_ITU_R_709_2,
                                   AVVideoYCbCrMatrixKey : AVVideoYCbCrMatrix_ITU_R_709_2
                               },
                               AVVideoCompressionPropertiesKey : @{
                                   AVVideoAverageBitRateKey : @(8000000),
                                   AVVideoExpectedSourceFrameRateKey : @(rate),
                                   AVVideoMaxKeyFrameIntervalKey : @(2 * rate)
                               }
                           }];
        AVAssetWriterInput* audio =
            [AVAssetWriterInput assetWriterInputWithMediaType:AVMediaTypeAudio
                                               outputSettings:@{
                                                   AVFormatIDKey : @(kAudioFormatMPEG4AAC),
                                                   AVSampleRateKey : @(hertz),
                                                   AVNumberOfChannelsKey : @2,
                                                   AVEncoderBitRateKey : @256000
                                               }];
        AVAssetWriterInputPixelBufferAdaptor* target = [AVAssetWriterInputPixelBufferAdaptor
            assetWriterInputPixelBufferAdaptorWithAssetWriterInput:video
                                       sourcePixelBufferAttributes:@{
                                           (NSString*)kCVPixelBufferPixelFormatTypeKey :
                                               @(kCVPixelFormatType_32BGRA),
                                           (NSString*)
                                           kCVPixelBufferWidthKey : @(format.width()),
                                           (NSString*)
                                           kCVPixelBufferHeightKey : @(format.height())
                                       }];
        if (![writer canAddInput:video] || ![writer canAddInput:audio])
            return broken;
        [writer addInput:video];
        [writer addInput:audio];
        if (![writer startWriting])
            return broken;
        [writer startSessionAtSourceTime:kCMTimeZero];
        const AudioStreamBasicDescription pcm{
            hertz, kAudioFormatLinearPCM, kAudioFormatFlagsNativeFloatPacked, 8, 1, 8, 2, 32, 0};
        CMAudioFormatDescriptionRef kind = nullptr;
        if (CMAudioFormatDescriptionCreate(nullptr, &pcm, 0, nullptr, 0, nullptr, nullptr, &kind) !=
            noErr)
            return broken;
        Camera camera(std::move(reel), format);
        std::array<float, 2 * block> samples{};
        // Der Ton darf vorauslaufen, sonst wartet die Datei auf ihn. Zu jedem
        // Block merkt sich `places` die Position zu Beginn seines Bildes.
        std::deque<double> places;
        bool good = true;
        bool wanted = true;
        int64_t frame = 0;
        int64_t heard = 0;
        int idle = 0;
        for (int shown = -1; good && wanted;) {
            @autoreleasepool {
                const auto left = velin_player_remaining(player);
                if (left == 0 && places.empty())
                    break;
                bool moved = false;
                if (left > 0 && places.size() < rate && audio.readyForMoreMediaData) {
                    double speed = 0;
                    uint32_t slot = 0;
                    places.push_back(velin_player_place(player, &speed));
                    samples.fill(0);
                    velin_player_render(player, samples.data(), block, &slot);
                    good = sound(audio, kind, samples.data(), block, heard++ * block);
                    moved = true;
                    if (velin_player_remaining(player) == 0)
                        [audio markAsFinished];
                }
                if (good && !places.empty() && video.readyForMoreMediaData) {
                    good = picture(target, camera, places.front(), frame++);
                    places.pop_front();
                    moved = true;
                }
                if (!moved)
                    [NSThread sleepForTimeInterval:0.0005];
                idle = moved ? 0 : idle + 1;
                good = good && idle < 40000 && writer.status == AVAssetWriterStatusWriting;
                const int percent = static_cast<int>(100 * static_cast<uint64_t>(frame) * block /
                                                     std::max<uint64_t>(1, whole));
                if (percent != std::exchange(shown, percent))
                    wanted = go(std::min(percent, 100));
            }
        }
        CFRelease(kind);
        if (!good || !wanted) {
            const auto why = reason(writer);
            [writer cancelWriting];
            return wanted ? broken + why : QStringLiteral("Videoexport abgebrochen.");
        }
        [video markAsFinished];
        [writer endSessionAtSourceTime:CMTimeMake(frame, rate)];
        dispatch_semaphore_t done = dispatch_semaphore_create(0);
        [writer finishWritingWithCompletionHandler:^{
          dispatch_semaphore_signal(done);
        }];
        dispatch_semaphore_wait(done, DISPATCH_TIME_FOREVER);
        if (writer.status != AVAssetWriterStatusCompleted)
            return broken + reason(writer);
    }
    std::error_code problem;
    std::filesystem::rename(draft.toStdString(), path.toStdString(), problem);
    return problem ? QString::fromStdString(problem.message()) : QString();
}
