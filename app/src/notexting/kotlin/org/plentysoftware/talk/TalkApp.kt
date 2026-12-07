package org.plentysoftware.talk

/** Plenty Phone's application: Fossify's plain one (Plenty Talk's builds on Messages', see src/talk). */
class TalkApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Move your data (Settings > Your data)
        TalkData.register(this)
        org.plentysoftware.talk.bin.CallBin.register()
        TalkSync.setUp(this)
        TalkSettingsFiles.register(false)
        TalkSettingsFiles.tidyCallNotes(this)
        org.plentysoftware.settings.SharedPages.issuesUrl = "https://github.com/plentysoftware/plenty-talk/issues"
        // Sync with your other phone and Sync through a folder: contacts, groups, call history and texts
        TalkPhoneSync.register(this)
    }
}
