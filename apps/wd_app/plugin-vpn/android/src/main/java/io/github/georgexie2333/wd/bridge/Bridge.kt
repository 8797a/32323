package io.github.georgexie2333.wd.bridge

/** 方法调用与回执类型。原服务层按这组接口编写，现在由 Tauri 插件实现。 */
class MethodCall(
    @JvmField val method: String,
    @JvmField val arguments: Any?,
) {
    @Suppress("UNCHECKED_CAST")
    fun <T> argument(key: String): T? = (arguments as? Map<String, Any?>)?.get(key) as T?
}

object MethodChannel {
    interface Result {
        fun success(result: Any?)

        fun error(
            errorCode: String,
            errorMessage: String?,
            errorDetails: Any?,
        )

        fun notImplemented()
    }
}
