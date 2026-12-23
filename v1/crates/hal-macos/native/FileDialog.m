#import <AppKit/AppKit.h>
#import <Foundation/Foundation.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <stdlib.h>
#include <string.h>

static NSString *rh_nsstring_or_nil(const char *raw) {
    if (raw == NULL || raw[0] == '\0') {
        return nil;
    }
    return [NSString stringWithUTF8String:raw];
}

static char *rh_strdup_nsstring(NSString *str) {
    if (str == nil) {
        return NULL;
    }
    const char *utf8 = [str UTF8String];
    if (utf8 == NULL || utf8[0] == '\0') {
        return NULL;
    }
    return strdup(utf8);
}

static void rh_run_on_main(dispatch_block_t block) {
    if ([NSThread isMainThread]) {
        block();
    } else {
        dispatch_sync(dispatch_get_main_queue(), block);
    }
}

static void rh_apply_initial_directory(NSSavePanel *panel, NSString *dir) {
    if (dir == nil || dir.length == 0) {
        return;
    }
    BOOL isDir = NO;
    if ([[NSFileManager defaultManager] fileExistsAtPath:dir isDirectory:&isDir] && isDir) {
        panel.directoryURL = [NSURL fileURLWithPath:dir isDirectory:YES];
    }
}

char *rh_file_dialog_save_json(
    const char *title_c,
    const char *default_dir_c,
    const char *default_name_c
) {
    NSString *title = rh_nsstring_or_nil(title_c);
    NSString *defaultDir = rh_nsstring_or_nil(default_dir_c);
    NSString *defaultName = rh_nsstring_or_nil(default_name_c);
    __block char *selected = NULL;

    rh_run_on_main(^{
        @autoreleasepool {
            [NSApp activateIgnoringOtherApps:YES];
            NSSavePanel *panel = [NSSavePanel savePanel];
            if (title != nil) {
                panel.title = title;
            }
            panel.canCreateDirectories = YES;
            panel.extensionHidden = NO;
            panel.allowedContentTypes = @[UTTypeJSON];
            panel.allowsOtherFileTypes = NO;
            rh_apply_initial_directory(panel, defaultDir);
            if (defaultName != nil) {
                panel.nameFieldStringValue = defaultName;
            }
            if ([panel runModal] == NSModalResponseOK && panel.URL != nil) {
                selected = rh_strdup_nsstring(panel.URL.path);
            }
        }
    });

    return selected;
}

char *rh_file_dialog_open_json(
    const char *title_c,
    const char *default_dir_c
) {
    NSString *title = rh_nsstring_or_nil(title_c);
    NSString *defaultDir = rh_nsstring_or_nil(default_dir_c);
    __block char *selected = NULL;

    rh_run_on_main(^{
        @autoreleasepool {
            [NSApp activateIgnoringOtherApps:YES];
            NSOpenPanel *panel = [NSOpenPanel openPanel];
            if (title != nil) {
                panel.title = title;
            }
            panel.canChooseFiles = YES;
            panel.canChooseDirectories = NO;
            panel.allowsMultipleSelection = NO;
            panel.allowedContentTypes = @[UTTypeJSON];
            rh_apply_initial_directory(panel, defaultDir);
            if ([panel runModal] == NSModalResponseOK && panel.URL != nil) {
                selected = rh_strdup_nsstring(panel.URL.path);
            }
        }
    });

    return selected;
}

void rh_file_dialog_free_string(char *ptr) {
    free(ptr);
}
