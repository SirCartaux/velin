// SPDX-License-Identifier: GPL-3.0-or-later
#include "Share.h"

#import <AVFoundation/AVFoundation.h>
#import <AppKit/AppKit.h>
#include <QFile>
#include <QWindow>

QString Share::label(const QString& file, const Label& label) {
    @autoreleasepool {
        NSURL* source = [NSURL fileURLWithPath:file.toNSString()];
        AVURLAsset* asset = [AVURLAsset URLAssetWithURL:source options:nil];
        AVAssetExportSession* session =
            [AVAssetExportSession exportSessionWithAsset:asset
                                              presetName:AVAssetExportPresetPassthrough];
        if (!session)
            return QStringLiteral("Die Werkangaben ließen sich nicht in die Aufnahme schreiben.");
        NSMutableArray<AVMetadataItem*>* items = [NSMutableArray array];
        const auto add = [&](AVMetadataIdentifier key, const QString& value) {
            if (value.isEmpty())
                return;
            AVMutableMetadataItem* item = [AVMutableMetadataItem metadataItem];
            item.identifier = key;
            item.value = value.toNSString();
            item.dataType = (NSString*)kCMMetadataBaseDataType_UTF8;
            [items addObject:item];
        };
        add(AVMetadataIdentifieriTunesMetadataSongName, label.title);
        add(AVMetadataIdentifieriTunesMetadataArtist, label.artist);
        add(AVMetadataIdentifieriTunesMetadataComposer, label.writer);
        add(AVMetadataIdentifieriTunesMetadataCopyright, label.rights);
        session.metadata = items;
        const auto fresh = file + QStringLiteral(".neu.m4a");
        QFile::remove(fresh);
        session.outputURL = [NSURL fileURLWithPath:fresh.toNSString()];
        session.outputFileType = AVFileTypeAppleM4A;
        dispatch_semaphore_t done = dispatch_semaphore_create(0);
        [session exportAsynchronouslyWithCompletionHandler:^{
          dispatch_semaphore_signal(done);
        }];
        dispatch_semaphore_wait(done, DISPATCH_TIME_FOREVER);
        NSError* error = nil;
        if (session.status != AVAssetExportSessionStatusCompleted ||
            ![NSFileManager.defaultManager replaceItemAtURL:source
                                              withItemAtURL:session.outputURL
                                             backupItemName:nil
                                                    options:0
                                           resultingItemURL:nil
                                                      error:&error]) {
            QFile::remove(fresh);
            return QStringLiteral("Die Werkangaben ließen sich nicht in die Aufnahme schreiben.");
        }
        return {};
    }
}
bool Share::offer(const QStringList& files, QWindow* window) {
    if (!window || files.isEmpty())
        return false;
    NSMutableArray<NSURL*>* items = [NSMutableArray array];
    for (const auto& file : files)
        [items addObject:[NSURL fileURLWithPath:file.toNSString()]];
    NSView* view = (__bridge NSView*)reinterpret_cast<void*>(window->winId());
    if (!view)
        return false;
    NSSharingServicePicker* picker = [[NSSharingServicePicker alloc] initWithItems:items];
    const NSRect middle = NSMakeRect(NSMidX(view.bounds), NSMidY(view.bounds), 1, 1);
    [picker showRelativeToRect:middle ofView:view preferredEdge:NSMinYEdge];
    return true;
}
void Share::reveal(const QString& path) {
    [NSWorkspace.sharedWorkspace
        activateFileViewerSelectingURLs:@[ [NSURL fileURLWithPath:path.toNSString()] ]];
}
