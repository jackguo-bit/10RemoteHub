// Native AppKit non-activating floating HUD panel for 10RemoteHub on macOS.
//
// Renders the 6 high-frequency desktop overlays (VoiceStatus, Toast, MouseMove, NineKey,
// Grid, AppSwitcher) directly with CoreGraphics + NSAttributedString inside a single reusable
// borderless NSPanel (~1-2 MB resident RAM, <10 ms display, zero WebKit WebView needed).
//
// Thread-safety: all public C functions may be called from any thread; AppKit mutations are
// marshalled to the main queue, and Grid click callbacks dispatch onto a background GCD queue
// so the main UI loop never contends on Rust runtime locks.

#import <AppKit/AppKit.h>
#import <CoreGraphics/CoreGraphics.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef void (*rh_native_hud_grid_cb)(void *ctx, size_t index);
typedef void (*rh_native_hud_drop_cb)(void *ctx);

static NSColor *RHColorFromArray(NSArray *arr, NSColor *fallback) {
    if (![arr isKindOfClass:[NSArray class]] || arr.count < 4) {
        return fallback;
    }
    CGFloat r = [arr[0] doubleValue] / 255.0;
    CGFloat g = [arr[1] doubleValue] / 255.0;
    CGFloat b = [arr[2] doubleValue] / 255.0;
    CGFloat a = [arr[3] doubleValue] / 255.0;
    return [NSColor colorWithSRGBRed:r green:g blue:b alpha:a];
}

static NSColor *RHPaletteColor(NSDictionary *palette, NSString *key, NSColor *fallback) {
    if (![palette isKindOfClass:[NSDictionary class]]) {
        return fallback;
    }
    return RHColorFromArray(palette[key], fallback);
}

static NSColor *RHWithAlpha(NSColor *color, CGFloat alpha) {
    return [color colorWithAlphaComponent:alpha];
}

static NSMutableParagraphStyle *RHParagraphStyle(NSTextAlignment align, NSLineBreakMode mode) {
    NSMutableParagraphStyle *ps = [[NSMutableParagraphStyle alloc] init];
    ps.alignment = align;
    ps.lineBreakMode = mode;
    return ps;
}

static void RHDrawTextInRect(
    NSString *text,
    NSRect rect,
    NSFont *font,
    NSColor *color,
    NSTextAlignment align,
    NSLineBreakMode breakMode,
    BOOL verticallyCenter
) {
    if (text.length == 0 || rect.size.width <= 1.0 || rect.size.height <= 1.0) {
        return;
    }
    NSDictionary *attrs = @{
        NSFontAttributeName: font,
        NSForegroundColorAttributeName: color,
        NSParagraphStyleAttributeName: RHParagraphStyle(align, breakMode),
    };
    NSRect drawRect = rect;
    if (verticallyCenter) {
        NSRect bounds = [text boundingRectWithSize:NSMakeSize(rect.size.width, rect.size.height)
                                           options:NSStringDrawingUsesLineFragmentOrigin | NSStringDrawingUsesFontLeading
                                        attributes:attrs];
        CGFloat h = MIN(ceil(bounds.size.height), rect.size.height);
        drawRect = NSMakeRect(rect.origin.x, rect.origin.y + floor((rect.size.height - h) * 0.5), rect.size.width, h);
    }
    [text drawWithRect:drawRect
               options:NSStringDrawingUsesLineFragmentOrigin | NSStringDrawingUsesFontLeading | NSStringDrawingTruncatesLastVisibleLine
            attributes:attrs];
}

static CGSize RHMeasureSingleLine(NSString *text, NSFont *font) {
    if (text.length == 0) {
        return CGSizeZero;
    }
    return [text sizeWithAttributes:@{ NSFontAttributeName: font }];
}

static void RHFillRoundedRect(NSRect rect, CGFloat radius, NSColor *fill) {
    NSBezierPath *path = [NSBezierPath bezierPathWithRoundedRect:rect xRadius:radius yRadius:radius];
    [fill setFill];
    [path fill];
}

static void RHStrokeRoundedRect(NSRect rect, CGFloat radius, CGFloat lineWidth, NSColor *stroke) {
    NSRect inset = NSInsetRect(rect, lineWidth * 0.5, lineWidth * 0.5);
    NSBezierPath *path = [NSBezierPath bezierPathWithRoundedRect:inset xRadius:radius yRadius:radius];
    path.lineWidth = lineWidth;
    [stroke setStroke];
    [path stroke];
}

@interface RHNativeHudPanel : NSPanel
@end

@implementation RHNativeHudPanel
- (BOOL)canBecomeKeyWindow {
    return NO;
}
- (BOOL)canBecomeMainWindow {
    return NO;
}
@end

@interface RHNativeHudView : NSView
@property (nonatomic, strong) NSDictionary *model;
@property (nonatomic, copy) NSString *litDigit;
@property (nonatomic, assign) NSInteger hoverCellIndex;
@property (nonatomic, copy) void (^onGridClick)(size_t index);
@end

@implementation RHNativeHudView {
    NSTrackingArea *_trackingArea;
}

- (instancetype)initWithFrame:(NSRect)frameRect {
    self = [super initWithFrame:frameRect];
    if (self) {
        _hoverCellIndex = -1;
    }
    return self;
}

- (BOOL)isFlipped {
    return YES;
}

- (BOOL)isOpaque {
    return NO;
}

- (BOOL)acceptsFirstMouse:(NSEvent *)event {
    (void)event;
    return YES;
}

- (void)updateTrackingAreas {
    [super updateTrackingAreas];
    if (_trackingArea) {
        [self removeTrackingArea:_trackingArea];
        _trackingArea = nil;
    }
    NSTrackingAreaOptions opts = NSTrackingMouseMoved | NSTrackingMouseEnteredAndExited
        | NSTrackingActiveAlways | NSTrackingInVisibleRect;
    _trackingArea = [[NSTrackingArea alloc] initWithRect:self.bounds options:opts owner:self userInfo:nil];
    [self addTrackingArea:_trackingArea];
}

- (NSInteger)hitTestGridAtPoint:(NSPoint)pt {
    NSDictionary *content = self.model[@"content"];
    if (![content isKindOfClass:[NSDictionary class]]) {
        return -1;
    }
    if (![content[@"kind"] isEqualToString:@"grid"]) {
        return -1;
    }
    NSArray *cells = content[@"cells"];
    if (![cells isKindOfClass:[NSArray class]]) {
        return -1;
    }
    for (NSDictionary *cell in cells) {
        if ([cell[@"empty"] boolValue]) {
            continue;
        }
        NSArray *r = cell[@"rect"];
        if (![r isKindOfClass:[NSArray class]] || r.count < 4) {
            continue;
        }
        NSRect rect = NSMakeRect([r[0] doubleValue], [r[1] doubleValue], [r[2] doubleValue], [r[3] doubleValue]);
        if (NSPointInRect(pt, rect)) {
            return [cell[@"index"] integerValue];
        }
    }
    return -1;
}

- (void)mouseMoved:(NSEvent *)event {
    NSPoint pt = [self convertPoint:event.locationInWindow fromView:nil];
    NSInteger hit = [self hitTestGridAtPoint:pt];
    if (hit != self.hoverCellIndex) {
        self.hoverCellIndex = hit;
        [self setNeedsDisplay:YES];
    }
}

- (void)mouseExited:(NSEvent *)event {
    (void)event;
    if (self.hoverCellIndex != -1) {
        self.hoverCellIndex = -1;
        [self setNeedsDisplay:YES];
    }
}

- (void)mouseUp:(NSEvent *)event {
    NSPoint pt = [self convertPoint:event.locationInWindow fromView:nil];
    NSInteger hit = [self hitTestGridAtPoint:pt];
    if (hit >= 0 && self.onGridClick) {
        self.onGridClick((size_t)hit);
    }
}

- (void)drawCardChrome:(NSRect)cardRect
                radius:(CGFloat)radius
               palette:(NSDictionary *)palette
         overrideBorder:(NSColor *)overrideBorder
{
    NSColor *cardBg = RHPaletteColor(palette, @"card_bg", [NSColor colorWithWhite:1.0 alpha:0.9]);
    NSColor *border = overrideBorder ?: RHPaletteColor(palette, @"card_border", [NSColor colorWithWhite:0.85 alpha:0.9]);
    NSColor *shadowCol = RHPaletteColor(palette, @"shadow", [NSColor colorWithWhite:0.0 alpha:0.2]);

    [NSGraphicsContext saveGraphicsState];
    NSShadow *shadow = [[NSShadow alloc] init];
    shadow.shadowColor = shadowCol;
    shadow.shadowOffset = NSMakeSize(0.0, -3.0); // In flipped view, negative height casts downward.
    shadow.shadowBlurRadius = 11.0;
    [shadow set];
    RHFillRoundedRect(cardRect, radius, cardBg);
    [NSGraphicsContext restoreGraphicsState];

    RHStrokeRoundedRect(cardRect, radius, 1.0, border);
}

- (void)drawVoiceStatus:(NSDictionary *)content cardRect:(NSRect)cardRect palette:(NSDictionary *)palette {
    NSString *label = content[@"label"] ?: @"";
    BOOL remoteMic = [content[@"remote_mic"] boolValue];
    BOOL showMeter = [content[@"show_meter"] boolValue];
    NSInteger level = [content[@"level"] integerValue];
    if (level < 8) level = 8;
    if (level > 100) level = 100;

    NSColor *ink = RHPaletteColor(palette, @"ink", [NSColor labelColor]);
    NSColor *dotColor = remoteMic
        ? RHPaletteColor(palette, @"bad", [NSColor systemRedColor])
        : RHPaletteColor(palette, @"accent", [NSColor systemBlueColor]);

    CGFloat padX = 16.0;
    CGFloat rowY = showMeter ? (cardRect.origin.y + 12.0) : (cardRect.origin.y + (cardRect.size.height - 20.0) * 0.5);
    CGFloat dotCx = cardRect.origin.x + padX + 9.0;
    CGFloat dotCy = rowY + 10.0;

    // Soft pulsing halo + solid indicator dot
    NSRect haloRect = NSMakeRect(dotCx - 9.0, dotCy - 9.0, 18.0, 18.0);
    [RHWithAlpha(dotColor, 0.22) setFill];
    [[NSBezierPath bezierPathWithOvalInRect:haloRect] fill];

    NSRect dotRect = NSMakeRect(dotCx - 5.0, dotCy - 5.0, 10.0, 10.0);
    [dotColor setFill];
    [[NSBezierPath bezierPathWithOvalInRect:dotRect] fill];

    CGFloat textX = cardRect.origin.x + padX + 18.0 + 10.0;
    CGFloat textW = NSMaxX(cardRect) - padX - textX;
    NSFont *font = [NSFont systemFontOfSize:13.5 weight:NSFontWeightSemibold];
    RHDrawTextInRect(label, NSMakeRect(textX, rowY, textW, 20.0), font, ink, NSTextAlignmentLeft, NSLineBreakByTruncatingTail, YES);

    if (showMeter) {
        CGFloat meterY = rowY + 20.0 + 8.0;
        CGFloat meterW = cardRect.size.width - padX * 2.0;
        CGFloat meterH = 5.5;
        NSRect trackRect = NSMakeRect(cardRect.origin.x + padX, meterY, meterW, meterH);
        NSColor *trackColor = RHPaletteColor(palette, @"meter_track", [NSColor colorWithWhite:0.5 alpha:0.2]);
        RHFillRoundedRect(trackRect, meterH * 0.5, trackColor);

        CGFloat fillW = MAX(meterH, meterW * ((CGFloat)level / 100.0));
        NSRect fillRect = NSMakeRect(trackRect.origin.x, trackRect.origin.y, fillW, meterH);
        [NSGraphicsContext saveGraphicsState];
        NSBezierPath *clip = [NSBezierPath bezierPathWithRoundedRect:trackRect xRadius:meterH * 0.5 yRadius:meterH * 0.5];
        [clip addClip];
        NSBezierPath *fillPath = [NSBezierPath bezierPathWithRoundedRect:fillRect xRadius:meterH * 0.5 yRadius:meterH * 0.5];
        NSColor *startCol = RHPaletteColor(palette, @"good", [NSColor systemGreenColor]);
        NSColor *endCol = RHPaletteColor(palette, @"accent", [NSColor systemBlueColor]);
        NSGradient *grad = [[NSGradient alloc] initWithStartingColor:startCol endingColor:endCol];
        [grad drawInBezierPath:fillPath angle:0.0];
        [NSGraphicsContext restoreGraphicsState];
    }
}

- (void)drawToast:(NSDictionary *)content cardRect:(NSRect)cardRect palette:(NSDictionary *)palette {
    NSString *msg = content[@"message"] ?: @"";
    BOOL isError = [content[@"is_error"] boolValue];
    NSColor *color = isError
        ? RHPaletteColor(palette, @"bad_ink", [NSColor systemRedColor])
        : RHPaletteColor(palette, @"ink", [NSColor labelColor]);
    NSRect textRect = NSInsetRect(cardRect, 20.0, 12.0);
    NSFont *font = [NSFont systemFontOfSize:14.0 weight:NSFontWeightSemibold];
    RHDrawTextInRect(msg, textRect, font, color, NSTextAlignmentCenter, NSLineBreakByWordWrapping, YES);
}

- (void)drawAppSwitcher:(NSDictionary *)content cardRect:(NSRect)cardRect palette:(NSDictionary *)palette {
    NSString *text = content[@"text"] ?: @"";
    NSColor *accent = RHPaletteColor(palette, @"accent", [NSColor systemBlueColor]);
    NSColor *ink = RHPaletteColor(palette, @"ink", [NSColor labelColor]);

    CGFloat barX = cardRect.origin.x + 18.0;
    CGFloat barY = cardRect.origin.y + (cardRect.size.height - 18.0) * 0.5;
    RHFillRoundedRect(NSMakeRect(barX, barY, 4.0, 18.0), 2.0, accent);

    CGFloat textX = barX + 4.0 + 10.0;
    CGFloat textW = NSMaxX(cardRect) - 18.0 - textX;
    NSFont *font = [NSFont systemFontOfSize:14.0 weight:NSFontWeightSemibold];
    RHDrawTextInRect(text, NSMakeRect(textX, cardRect.origin.y + 8.0, textW, cardRect.size.height - 16.0), font, ink, NSTextAlignmentLeft, NSLineBreakByTruncatingTail, YES);
}

- (void)drawMouseMove:(NSDictionary *)content cardRect:(NSRect)cardRect palette:(NSDictionary *)palette {
    BOOL up = [content[@"up"] boolValue];
    BOOL down = [content[@"down"] boolValue];
    BOOL left = [content[@"left"] boolValue];
    BOOL right = [content[@"right"] boolValue];
    BOOL dragging = [content[@"dragging"] boolValue];

    NSString *title = content[@"title"] ?: @"";
    NSString *status = content[@"status"] ?: @"";
    NSString *hint = content[@"hint"] ?: @"";
    NSString *exitText = content[@"exit_text"] ?: @"";

    NSColor *accent = RHPaletteColor(palette, @"accent", [NSColor systemBlueColor]);
    NSColor *accentSoft = RHPaletteColor(palette, @"accent_soft", [NSColor colorWithRed:0.9 green:0.95 blue:1.0 alpha:1.0]);
    NSColor *accentDeep = RHPaletteColor(palette, @"accent_deep", [NSColor systemBlueColor]);
    NSColor *warn = RHPaletteColor(palette, @"warn", [NSColor systemOrangeColor]);
    NSColor *warnSoft = RHPaletteColor(palette, @"warn_soft", [NSColor colorWithRed:1.0 green:0.6 blue:0.0 alpha:0.2]);
    NSColor *warnInk = RHPaletteColor(palette, @"warn_ink", [NSColor systemOrangeColor]);
    NSColor *dpadBg = RHPaletteColor(palette, @"dpad_bg", [NSColor colorWithWhite:0.5 alpha:0.15]);
    NSColor *ink = RHPaletteColor(palette, @"ink", [NSColor labelColor]);
    NSColor *muted = RHPaletteColor(palette, @"muted", [NSColor secondaryLabelColor]);

    // 3x3 mini D-pad on the left
    CGFloat dpadOriginX = cardRect.origin.x + 14.0;
    CGFloat dpadOriginY = cardRect.origin.y + (cardRect.size.height - 58.0) * 0.5;
    NSFont *keyFont = [NSFont systemFontOfSize:11.0 weight:NSFontWeightBold];

    struct { int col; int row; NSString *glyph; BOOL lit; BOOL drag; } keys[5] = {
        { 1, 0, @"↑", up, NO },
        { 0, 1, @"←", left, NO },
        { 1, 1, @"●", NO, dragging },
        { 2, 1, @"→", right, NO },
        { 1, 2, @"↓", down, NO },
    };
    for (int i = 0; i < 5; i++) {
        NSRect kr = NSMakeRect(dpadOriginX + keys[i].col * 20.0, dpadOriginY + keys[i].row * 20.0, 18.0, 18.0);
        NSColor *bg = keys[i].drag ? warn : (keys[i].lit ? accent : dpadBg);
        NSColor *fg = (keys[i].drag || keys[i].lit) ? [NSColor whiteColor] : muted;
        RHFillRoundedRect(kr, 5.0, bg);
        RHDrawTextInRect(keys[i].glyph, kr, keyFont, fg, NSTextAlignmentCenter, NSLineBreakByClipping, YES);
    }

    // Main column on the right
    CGFloat mainX = dpadOriginX + 58.0 + 12.0;
    CGFloat mainW = NSMaxX(cardRect) - 14.0 - mainX;
    CGFloat headY = cardRect.origin.y + 12.0;

    // Status dot
    NSColor *dotCol = dragging ? warn : accent;
    CGFloat dCx = mainX + 5.0;
    CGFloat dCy = headY + 10.0;
    [RHWithAlpha(dotCol, 0.24) setFill];
    [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(dCx - 7.0, dCy - 7.0, 14.0, 14.0)] fill];
    [dotCol setFill];
    [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(dCx - 4.0, dCy - 4.0, 8.0, 8.0)] fill];

    // Title
    NSFont *titleFont = [NSFont systemFontOfSize:14.0 weight:NSFontWeightBold];
    CGSize titleSz = RHMeasureSingleLine(title, titleFont);
    CGFloat titleX = mainX + 16.0;
    RHDrawTextInRect(title, NSMakeRect(titleX, headY, ceil(titleSz.width) + 2.0, 20.0), titleFont, ink, NSTextAlignmentLeft, NSLineBreakByClipping, YES);

    // Status pill
    NSFont *pillFont = [NSFont systemFontOfSize:11.0 weight:NSFontWeightSemibold];
    CGSize pillSz = RHMeasureSingleLine(status, pillFont);
    CGFloat pillW = ceil(pillSz.width) + 18.0;
    CGFloat pillX = titleX + ceil(titleSz.width) + 8.0;
    NSRect pillRect = NSMakeRect(pillX, headY + 1.0, pillW, 18.0);
    RHFillRoundedRect(pillRect, 9.0, dragging ? warnSoft : accentSoft);
    RHDrawTextInRect(status, pillRect, pillFont, dragging ? warnInk : accentDeep, NSTextAlignmentCenter, NSLineBreakByClipping, YES);

    // Hint & exit lines
    NSFont *hintFont = [NSFont systemFontOfSize:11.5 weight:NSFontWeightRegular];
    RHDrawTextInRect(hint, NSMakeRect(mainX, headY + 25.0, mainW, 17.0), hintFont, muted, NSTextAlignmentLeft, NSLineBreakByTruncatingTail, YES);

    NSFont *exitFont = [NSFont systemFontOfSize:11.0 weight:NSFontWeightRegular];
    RHDrawTextInRect(exitText, NSMakeRect(mainX, headY + 44.0, mainW, 16.0), exitFont, RHWithAlpha(muted, 0.85), NSTextAlignmentLeft, NSLineBreakByTruncatingTail, YES);
}

- (void)drawNineKey:(NSDictionary *)content cardRect:(NSRect)cardRect palette:(NSDictionary *)palette {
    BOOL compact = [content[@"compact"] boolValue];
    NSString *title = content[@"title"] ?: @"";
    NSString *modeLabel = content[@"mode_label"] ?: @"";
    NSString *preview = content[@"preview"] ?: @"";
    BOOL placeholder = [content[@"placeholder"] boolValue];
    NSArray *candidates = content[@"candidates"];
    NSString *hint = content[@"hint"] ?: @"";
    NSArray *keypad = content[@"keypad"];

    NSColor *accent = RHPaletteColor(palette, @"accent", [NSColor systemBlueColor]);
    NSColor *accentSoft = RHPaletteColor(palette, @"accent_soft", [NSColor colorWithRed:0.9 green:0.95 blue:1.0 alpha:1.0]);
    NSColor *accentDeep = RHPaletteColor(palette, @"accent_deep", [NSColor systemBlueColor]);
    NSColor *sunken = RHPaletteColor(palette, @"sunken_bg", [NSColor colorWithWhite:0.97 alpha:1.0]);
    NSColor *panelBg = RHPaletteColor(palette, @"panel_bg", [NSColor whiteColor]);
    NSColor *line = RHPaletteColor(palette, @"line", [NSColor colorWithWhite:0.88 alpha:1.0]);
    NSColor *lineStrong = RHPaletteColor(palette, @"line_strong", [NSColor colorWithWhite:0.84 alpha:1.0]);
    NSColor *ink = RHPaletteColor(palette, @"ink", [NSColor labelColor]);
    NSColor *muted = RHPaletteColor(palette, @"muted", [NSColor secondaryLabelColor]);
    NSColor *faint = RHPaletteColor(palette, @"faint", [NSColor tertiaryLabelColor]);

    CGFloat mainX = cardRect.origin.x + 16.0;

    if (!compact && [keypad isKindOfClass:[NSArray class]] && keypad.count > 0) {
        CGFloat padX = cardRect.origin.x + 16.0;
        CGFloat padY = cardRect.origin.y + 14.0;
        CGFloat keyW = 46.0;
        CGFloat keyH = 40.0;
        CGFloat gap = 5.0;
        NSFont *digitFont = [NSFont systemFontOfSize:14.0 weight:NSFontWeightBold];
        NSFont *lettersFont = [NSFont systemFontOfSize:10.0 weight:NSFontWeightRegular];

        for (NSUInteger i = 0; i < keypad.count && i < 12; i++) {
            NSDictionary *k = keypad[i];
            NSString *digit = k[@"digit"] ?: @"";
            NSString *letters = k[@"letters"] ?: @"";
            BOOL isLit = (self.litDigit.length > 0 && [self.litDigit isEqualToString:digit]);

            NSUInteger col = i % 3;
            NSUInteger row = i / 3;
            NSRect kr = NSMakeRect(padX + col * (keyW + gap), padY + row * (keyH + gap), keyW, keyH);

            RHFillRoundedRect(kr, 8.0, isLit ? accent : sunken);
            RHStrokeRoundedRect(kr, 8.0, 1.0, isLit ? accent : lineStrong);

            NSColor *digitCol = isLit ? [NSColor whiteColor] : ink;
            NSColor *letCol = isLit ? [NSColor whiteColor] : muted;
            RHDrawTextInRect(digit, NSMakeRect(kr.origin.x, kr.origin.y + 5.0, kr.size.width, 17.0), digitFont, digitCol, NSTextAlignmentCenter, NSLineBreakByClipping, YES);
            RHDrawTextInRect(letters, NSMakeRect(kr.origin.x, kr.origin.y + 22.0, kr.size.width, 14.0), lettersFont, letCol, NSTextAlignmentCenter, NSLineBreakByClipping, YES);
        }
        mainX = padX + 3.0 * keyW + 2.0 * gap + 16.0;
    }

    CGFloat mainW = NSMaxX(cardRect) - 18.0 - mainX;
    CGFloat y = cardRect.origin.y + 14.0;

    // Header: accent bar + title + mode pill
    RHFillRoundedRect(NSMakeRect(mainX, y + 1.0, 4.0, 18.0), 2.0, accent);
    NSFont *titleFont = [NSFont systemFontOfSize:14.0 weight:NSFontWeightBold];
    CGSize titleSz = RHMeasureSingleLine(title, titleFont);
    CGFloat titleX = mainX + 12.0;
    RHDrawTextInRect(title, NSMakeRect(titleX, y, ceil(titleSz.width) + 2.0, 20.0), titleFont, ink, NSTextAlignmentLeft, NSLineBreakByClipping, YES);

    NSFont *pillFont = [NSFont systemFontOfSize:11.0 weight:NSFontWeightSemibold];
    CGSize pillSz = RHMeasureSingleLine(modeLabel, pillFont);
    CGFloat pillW = ceil(pillSz.width) + 18.0;
    NSRect pillRect = NSMakeRect(titleX + ceil(titleSz.width) + 8.0, y + 1.0, pillW, 18.0);
    RHFillRoundedRect(pillRect, 9.0, accentSoft);
    RHDrawTextInRect(modeLabel, pillRect, pillFont, accentDeep, NSTextAlignmentCenter, NSLineBreakByClipping, YES);

    // Composition input field
    y += 29.0;
    NSRect fieldRect = NSMakeRect(mainX, y, mainW, 38.0);
    RHFillRoundedRect(fieldRect, 10.0, sunken);
    RHStrokeRoundedRect(fieldRect, 10.0, 1.0, line);
    NSFont *compFont = placeholder
        ? [NSFont systemFontOfSize:15.0 weight:NSFontWeightMedium]
        : [NSFont systemFontOfSize:17.0 weight:NSFontWeightSemibold];
    RHDrawTextInRect(
        preview,
        NSInsetRect(fieldRect, 12.0, 4.0),
        compFont,
        placeholder ? faint : ink,
        NSTextAlignmentLeft,
        NSLineBreakByTruncatingTail,
        YES
    );

    // 4 candidate slots
    y += 38.0 + 10.0;
    CGFloat candGap = 6.0;
    CGFloat candW = floor((mainW - candGap * 3.0) / 4.0);
    CGFloat candH = 36.0;
    NSFont *candFont = [NSFont systemFontOfSize:16.0 weight:NSFontWeightRegular];
    NSFont *candSelFont = [NSFont systemFontOfSize:16.0 weight:NSFontWeightBold];

    if ([candidates isKindOfClass:[NSArray class]]) {
        for (NSUInteger i = 0; i < candidates.count && i < 4; i++) {
            NSDictionary *c = candidates[i];
            if ([c[@"empty"] boolValue]) {
                continue;
            }
            NSString *text = c[@"text"] ?: @"";
            BOOL sel = [c[@"selected"] boolValue];
            NSRect cr = NSMakeRect(mainX + i * (candW + candGap), y, candW, candH);
            RHFillRoundedRect(cr, 8.0, sel ? accent : panelBg);
            RHStrokeRoundedRect(cr, 8.0, 1.0, sel ? accent : lineStrong);
            RHDrawTextInRect(
                text,
                NSInsetRect(cr, 6.0, 2.0),
                sel ? candSelFont : candFont,
                sel ? [NSColor whiteColor] : ink,
                NSTextAlignmentCenter,
                NSLineBreakByTruncatingTail,
                YES
            );
        }
    }

    // Bottom hint line
    CGFloat hintY = NSMaxY(cardRect) - 14.0 - 17.0;
    NSFont *hintFont = [NSFont systemFontOfSize:12.0 weight:NSFontWeightRegular];
    RHDrawTextInRect(hint, NSMakeRect(mainX, hintY, mainW, 17.0), hintFont, muted, NSTextAlignmentLeft, NSLineBreakByTruncatingTail, YES);
}

- (void)drawGrid:(NSDictionary *)content cardRect:(NSRect)cardRect palette:(NSDictionary *)palette {
    NSString *title = content[@"title"] ?: @"";
    NSArray *cells = content[@"cells"];

    NSColor *accent = RHPaletteColor(palette, @"accent", [NSColor systemBlueColor]);
    NSColor *accentSoft = RHPaletteColor(palette, @"accent_soft", [NSColor colorWithRed:0.9 green:0.95 blue:1.0 alpha:1.0]);
    NSColor *accentDeep = RHPaletteColor(palette, @"accent_deep", [NSColor systemBlueColor]);
    NSColor *sunken = RHPaletteColor(palette, @"sunken_bg", [NSColor colorWithWhite:0.97 alpha:1.0]);
    NSColor *line = RHPaletteColor(palette, @"line", [NSColor colorWithWhite:0.88 alpha:1.0]);
    NSColor *lineHover = RHPaletteColor(palette, @"line_hover", [NSColor colorWithWhite:0.78 alpha:1.0]);
    NSColor *ink = RHPaletteColor(palette, @"ink", [NSColor labelColor]);
    NSColor *muted = RHPaletteColor(palette, @"muted", [NSColor secondaryLabelColor]);

    // Header
    CGFloat headX = cardRect.origin.x + 16.0;
    CGFloat headY = cardRect.origin.y + 16.0;
    RHFillRoundedRect(NSMakeRect(headX, headY + 2.0, 4.0, 18.0), 2.0, accent);
    NSFont *titleFont = [NSFont systemFontOfSize:15.0 weight:NSFontWeightBold];
    RHDrawTextInRect(title, NSMakeRect(headX + 12.0, headY, cardRect.size.width - 44.0, 22.0), titleFont, ink, NSTextAlignmentLeft, NSLineBreakByTruncatingTail, YES);

    if (![cells isKindOfClass:[NSArray class]]) {
        return;
    }

    NSFont *numFont = [NSFont monospacedDigitSystemFontOfSize:11.0 weight:NSFontWeightSemibold];
    NSFont *cellFont = [NSFont systemFontOfSize:13.0 weight:NSFontWeightSemibold];

    for (NSDictionary *cell in cells) {
        NSArray *r = cell[@"rect"];
        if (![r isKindOfClass:[NSArray class]] || r.count < 4) {
            continue;
        }
        NSRect rect = NSMakeRect([r[0] doubleValue], [r[1] doubleValue], [r[2] doubleValue], [r[3] doubleValue]);
        NSInteger idx = [cell[@"index"] integerValue];
        NSInteger dispNum = [cell[@"display_num"] integerValue];
        NSString *cellTitle = cell[@"title"] ?: @"";
        BOOL active = [cell[@"active"] boolValue];
        BOOL empty = [cell[@"empty"] boolValue];
        BOOL hovered = (!empty && idx == self.hoverCellIndex);

        [NSGraphicsContext saveGraphicsState];
        CGContextRef cg = [[NSGraphicsContext currentContext] CGContext];
        if (empty) {
            CGContextSetAlpha(cg, 0.45);
        }

        NSColor *bg = active ? accentSoft : sunken;
        NSColor *border = active ? accent : (hovered ? lineHover : line);
        CGFloat borderW = (active || hovered) ? 1.5 : 1.0;

        RHFillRoundedRect(rect, 9.0, bg);
        RHStrokeRoundedRect(rect, 9.0, borderW, border);

        NSString *numStr = [NSString stringWithFormat:@"%ld", (long)dispNum];
        RHDrawTextInRect(
            numStr,
            NSMakeRect(rect.origin.x + 10.0, rect.origin.y + 8.0, rect.size.width - 20.0, 15.0),
            numFont,
            active ? accentDeep : muted,
            NSTextAlignmentLeft,
            NSLineBreakByClipping,
            NO
        );

        RHDrawTextInRect(
            cellTitle,
            NSMakeRect(rect.origin.x + 10.0, rect.origin.y + 26.0, rect.size.width - 20.0, rect.size.height - 34.0),
            cellFont,
            active ? accentDeep : ink,
            NSTextAlignmentLeft,
            NSLineBreakByWordWrapping,
            NO
        );

        [NSGraphicsContext restoreGraphicsState];
    }
}

- (void)drawRect:(NSRect)dirtyRect {
    (void)dirtyRect;
    NSRectFillUsingOperation(self.bounds, NSCompositingOperationClear);

    CGContextRef cg = [[NSGraphicsContext currentContext] CGContext];
    if (cg) {
        CGContextSetAllowsFontSmoothing(cg, false);
        CGContextSetShouldSmoothFonts(cg, false);
        CGContextSetAllowsAntialiasing(cg, true);
        CGContextSetShouldAntialias(cg, true);
    }

    NSDictionary *model = self.model;
    if (![model isKindOfClass:[NSDictionary class]]) {
        return;
    }
    NSDictionary *palette = model[@"palette"];
    NSDictionary *content = model[@"content"];
    if (![palette isKindOfClass:[NSDictionary class]] || ![content isKindOfClass:[NSDictionary class]]) {
        return;
    }

    CGFloat margin = [model[@"margin"] doubleValue];
    CGFloat radius = [model[@"corner_radius"] doubleValue];
    NSRect cardRect = NSInsetRect(self.bounds, margin, margin);
    NSString *kind = content[@"kind"] ?: @"";

    NSColor *overrideBorder = nil;
    if ([kind isEqualToString:@"toast"] && [content[@"is_error"] boolValue]) {
        overrideBorder = RHPaletteColor(palette, @"bad_border", nil);
    } else if ([kind isEqualToString:@"mouse_move"] && [content[@"dragging"] boolValue]) {
        overrideBorder = RHPaletteColor(palette, @"warn_border", nil);
    }

    [self drawCardChrome:cardRect radius:radius palette:palette overrideBorder:overrideBorder];

    if ([kind isEqualToString:@"voice_status"]) {
        [self drawVoiceStatus:content cardRect:cardRect palette:palette];
    } else if ([kind isEqualToString:@"toast"]) {
        [self drawToast:content cardRect:cardRect palette:palette];
    } else if ([kind isEqualToString:@"app_switcher"]) {
        [self drawAppSwitcher:content cardRect:cardRect palette:palette];
    } else if ([kind isEqualToString:@"mouse_move"]) {
        [self drawMouseMove:content cardRect:cardRect palette:palette];
    } else if ([kind isEqualToString:@"nine_key"]) {
        [self drawNineKey:content cardRect:cardRect palette:palette];
    } else if ([kind isEqualToString:@"grid"]) {
        [self drawGrid:content cardRect:cardRect palette:palette];
    }
}

@end

@interface RHNativeHudController : NSObject {
@public
    rh_native_hud_grid_cb _cb;
    rh_native_hud_drop_cb _dropCb;
    void *_ctx;
    _Atomic uint64_t _seq;
    _Atomic bool _visible;
    _Atomic bool _destroyed;
    RHNativeHudPanel *_panel;
    RHNativeHudView *_view;
    uint64_t _highlightGen;
}
@end

@implementation RHNativeHudController

- (void)dealloc {
    if (_dropCb && _ctx) {
        _dropCb(_ctx);
        _ctx = NULL;
        _dropCb = NULL;
    }
}

- (void)ensurePanelOnMain {
    if (_panel) {
        return;
    }
    NSRect initial = NSMakeRect(0.0, 0.0, 260.0, 80.0);
    NSWindowStyleMask style = NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel;
    _panel = [[RHNativeHudPanel alloc] initWithContentRect:initial
                                                 styleMask:style
                                                   backing:NSBackingStoreBuffered
                                                     defer:NO];
    _panel.floatingPanel = YES;
    _panel.hidesOnDeactivate = NO;
    _panel.level = NSStatusWindowLevel;
    _panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces
        | NSWindowCollectionBehaviorStationary
        | NSWindowCollectionBehaviorFullScreenAuxiliary
        | NSWindowCollectionBehaviorIgnoresCycle;
    _panel.opaque = NO;
    _panel.backgroundColor = [NSColor clearColor];
    _panel.hasShadow = NO;
    _panel.ignoresMouseEvents = YES;
    _panel.releasedWhenClosed = NO;

    _view = [[RHNativeHudView alloc] initWithFrame:NSMakeRect(0.0, 0.0, initial.size.width, initial.size.height)];
    _view.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    __weak RHNativeHudController *weakSelf = self;
    _view.onGridClick = ^(size_t idx) {
        RHNativeHudController *strong = weakSelf;
        if (!strong || atomic_load(&strong->_destroyed)) {
            return;
        }
        rh_native_hud_grid_cb cb = strong->_cb;
        void *ctx = strong->_ctx;
        if (!cb) {
            return;
        }
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INTERACTIVE, 0), ^{
            if (!atomic_load(&strong->_destroyed)) {
                cb(ctx, idx);
            }
        });
    };
    _panel.contentView = _view;
}

- (void)applyModelOnMain:(NSDictionary *)model x:(double)x y:(double)y seq:(uint64_t)seq {
    if (atomic_load(&_destroyed) || atomic_load(&_seq) != seq) {
        return;
    }
    [self ensurePanelOnMain];

    double w = [model[@"width"] doubleValue];
    double h = [model[@"height"] doubleValue];
    if (w < 40.0) w = 40.0;
    if (h < 24.0) h = 24.0;
    BOOL clickable = [model[@"clickable"] boolValue];

    // Convert top-left logical coordinates (Tauri / CoreGraphics) to AppKit bottom-left coordinates.
    NSArray<NSScreen *> *screens = [NSScreen screens];
    CGFloat primaryH = screens.count > 0 ? screens[0].frame.size.height : 1080.0;
    NSRect frame = NSMakeRect(x, primaryH - y - h, w, h);

    NSString *prevKind = _view.model[@"content"][@"kind"];
    NSString *nextKind = model[@"content"][@"kind"];
    if (![prevKind isEqualToString:nextKind]) {
        _view.hoverCellIndex = -1;
    }

    _view.model = model;
    _panel.ignoresMouseEvents = !clickable;
    _panel.acceptsMouseMovedEvents = clickable;

    // Nine-Key keypad press pulse (160 ms auto-clear).
    if ([nextKind isEqualToString:@"nine_key"]) {
        NSString *hl = model[@"content"][@"highlight"];
        if ([hl isKindOfClass:[NSString class]] && hl.length > 0) {
            _view.litDigit = hl;
            uint64_t gen = ++_highlightGen;
            __weak RHNativeHudController *weakSelf = self;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(160 * NSEC_PER_MSEC)), dispatch_get_main_queue(), ^{
                RHNativeHudController *strong = weakSelf;
                if (strong && !atomic_load(&strong->_destroyed) && strong->_highlightGen == gen) {
                    strong->_view.litDigit = nil;
                    [strong->_view setNeedsDisplay:YES];
                }
            });
        } else if (![prevKind isEqualToString:@"nine_key"]) {
            _view.litDigit = nil;
        }
    } else {
        _view.litDigit = nil;
        _highlightGen++;
    }

    if (!NSEqualRects(_panel.frame, frame)) {
        [_panel setFrame:frame display:NO];
    }
    _view.frame = NSMakeRect(0.0, 0.0, w, h);
    [_view setNeedsDisplay:YES];
    [_panel orderFrontRegardless];
    atomic_store(&_visible, true);
}

- (void)hideOnMain:(uint64_t)seq {
    if (atomic_load(&_destroyed) || atomic_load(&_seq) != seq) {
        return;
    }
    _highlightGen++;
    if (_view) {
        _view.litDigit = nil;
        _view.hoverCellIndex = -1;
    }
    if (_panel) {
        [_panel orderOut:nil];
    }
    atomic_store(&_visible, false);
}

- (void)destroyOnMain {
    _highlightGen++;
    if (_panel) {
        [_panel orderOut:nil];
        [_panel close];
        _panel = nil;
    }
    _view = nil;
    atomic_store(&_visible, false);
}

@end

static void RHRunOnMain(void (^block)(void)) {
    if ([NSThread isMainThread]) {
        block();
    } else {
        dispatch_async(dispatch_get_main_queue(), block);
    }
}

void *rh_native_hud_create(rh_native_hud_grid_cb cb, rh_native_hud_drop_cb drop_cb, void *ctx) {
    @autoreleasepool {
        RHNativeHudController *ctrl = [[RHNativeHudController alloc] init];
        ctrl->_cb = cb;
        ctrl->_dropCb = drop_cb;
        ctrl->_ctx = ctx;
        atomic_init(&ctrl->_seq, 0);
        atomic_init(&ctrl->_visible, false);
        atomic_init(&ctrl->_destroyed, false);
        return (__bridge_retained void *)ctrl;
    }
}

void rh_native_hud_show(void *handle, const uint8_t *json_utf8, size_t json_len, double x, double y) {
    if (!handle || !json_utf8 || json_len == 0) {
        return;
    }
    @autoreleasepool {
        RHNativeHudController *ctrl = (__bridge RHNativeHudController *)handle;
        if (atomic_load(&ctrl->_destroyed)) {
            return;
        }
        NSData *data = [NSData dataWithBytes:json_utf8 length:json_len];
        NSError *err = nil;
        id parsed = [NSJSONSerialization JSONObjectWithData:data options:0 error:&err];
        if (err || ![parsed isKindOfClass:[NSDictionary class]]) {
            return;
        }
        NSDictionary *model = (NSDictionary *)parsed;
        uint64_t seq = atomic_fetch_add(&ctrl->_seq, 1) + 1;
        atomic_store(&ctrl->_visible, true);
        RHRunOnMain(^{
            [ctrl applyModelOnMain:model x:x y:y seq:seq];
        });
    }
}

void rh_native_hud_hide(void *handle) {
    if (!handle) {
        return;
    }
    @autoreleasepool {
        RHNativeHudController *ctrl = (__bridge RHNativeHudController *)handle;
        if (atomic_load(&ctrl->_destroyed)) {
            return;
        }
        uint64_t seq = atomic_fetch_add(&ctrl->_seq, 1) + 1;
        atomic_store(&ctrl->_visible, false);
        RHRunOnMain(^{
            [ctrl hideOnMain:seq];
        });
    }
}

bool rh_native_hud_is_visible(void *handle) {
    if (!handle) {
        return false;
    }
    RHNativeHudController *ctrl = (__bridge RHNativeHudController *)handle;
    return atomic_load(&ctrl->_visible);
}

bool rh_macos_is_dark_mode(void) {
    @autoreleasepool {
        NSString *style = [[NSUserDefaults standardUserDefaults] stringForKey:@"AppleInterfaceStyle"];
        return [style isKindOfClass:[NSString class]] && [style isEqualToString:@"Dark"];
    }
}

void rh_native_hud_destroy(void *handle) {
    if (!handle) {
        return;
    }
    @autoreleasepool {
        RHNativeHudController *ctrl = (__bridge_transfer RHNativeHudController *)handle;
        atomic_fetch_add(&ctrl->_seq, 1);
        atomic_store(&ctrl->_destroyed, true);
        atomic_store(&ctrl->_visible, false);
        ctrl->_cb = NULL;
        RHRunOnMain(^{
            [ctrl destroyOnMain];
        });
    }
}
