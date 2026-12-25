package run.bespex.daylet

import android.content.Context
import run.bespex.daylet.kit.KeystoreSecretStore

/**
 * The password of the account under a key of the Android Keystore, delegated to
 * [KeystoreSecretStore] from `bespex/kit`.
 */
class SecretStore(context: Context) {
    private val store = KeystoreSecretStore(context, ALIAS)

    fun put(name: String, value: String) = store.put(name, value)
    fun get(name: String): String? = store.get(name)
    fun remove(name: String) = store.remove(name)

    companion object {
        private const val ALIAS = "daylet-secrets"
    }
}
