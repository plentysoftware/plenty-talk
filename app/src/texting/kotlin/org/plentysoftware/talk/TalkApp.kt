package org.plentysoftware.talk

/**
 * Plenty Talk's application. Messages' application already does what the whole app needs at start
 * (watches contacts so message names stay right, re-schedules scheduled messages, app lock); Phone and
 * Contacts used Fossify's plain one, so Talk builds on Messages'.
 */
class TalkApp : org.fossify.messages.App() {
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
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_message_extras")
        org.plentysoftware.settings.SharedPages.issuesUrl = "https://github.com/plentysoftware/plenty-talk/issues"
        // Sync with your other phone and Sync through a folder: contacts, groups, call history and texts
        TalkPhoneSync.register(this)
        org.plentysoftware.bin.PlentyBin.otherBins.add(getString(org.fossify.phone.R.string.talk_deleted_texts) to { a -> org.plentysoftware.talk.texting.Texting.openRecycleBin(a) })
    }
}
