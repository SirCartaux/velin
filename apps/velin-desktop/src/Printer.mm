// SPDX-License-Identifier: GPL-3.0-or-later
#include "Printer.h"

#import <AppKit/AppKit.h>
#import <PDFKit/PDFKit.h>

QString Printer::show(const QString& file, const QString& title) {
    PDFDocument* document =
        [[PDFDocument alloc] initWithURL:[NSURL fileURLWithPath:file.toNSString()]];
    if (!document || document.pageCount == 0)
        return QStringLiteral("Die Seiten konnten nicht vorbereitet werden.");
    NSPrintInfo* info = [[NSPrintInfo sharedPrintInfo] copy];
    const NSSize size = [[document pageAtIndex:0] boundsForBox:kPDFDisplayBoxMediaBox].size;
    info.orientation =
        size.width > size.height ? NSPaperOrientationLandscape : NSPaperOrientationPortrait;
    info.topMargin = info.bottomMargin = info.leftMargin = info.rightMargin = 0;
    NSPrintOperation* print =
        [document printOperationForPrintInfo:info
                                 scalingMode:kPDFPrintPageScaleDownToFit
                                  autoRotate:YES];
    if (!print)
        return QStringLiteral("Das System bietet kein Druckfenster an.");
    print.jobTitle = title.toNSString();
    [print runOperation];
    return {};
}
