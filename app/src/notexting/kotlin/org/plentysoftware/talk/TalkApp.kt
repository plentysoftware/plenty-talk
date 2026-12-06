package org.plentysoftware.talk

/** Plenty Phone's application: Fossify's plain one (Plenty Talk's builds on Messages', see src/talk). */
class TalkApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Move your data (Settings > Your data)
        TalkData.register(this)
        org.plentysoftware.talk.bin.CallBin.register()
        TalkSync.setUp(this)
        // call notes go with Move to a new phone and Export everything (one entry per call)
        org.plentysoftware.settings.PlentySettingsFile.addFile(org.plentysoftware.talk.calls.CallExtras.PREFS, anyKeys = true)
        // the app's other settings files: backups, contact groups' sharing (and texts' extras in Talk and Messages)
        org.plentysoftware.settings.PlentySettingsFile.addFile(TalkBackup.PREFS)
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_contact_groups")
        org.plentysoftware.settings.SharedPages.issuesUrl = "https://github.com/plentysoftware/plenty-talk/issues"
        // Sync with your other phone and Sync through a folder: contacts, groups, call history and texts
        TalkPhoneSync.register(this)
    }
}
