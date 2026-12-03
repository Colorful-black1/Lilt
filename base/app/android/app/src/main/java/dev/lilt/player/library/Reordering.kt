package dev.lilt.player.library

/**
 * Returns [items] with the element at [from] inserted at [to]. Invalid moves
 * return the original list so callers can skip the database write.
 */
fun <T> movedItem(items: List<T>, from: Int, to: Int): List<T> {
    if (from == to || from !in items.indices || to !in items.indices) return items
    val result = items.toMutableList()
    val item = result.removeAt(from)
    result.add(to, item)
    return result
}

/**
 * Returns [current] with every entry of [removed] put back at the index it was
 * cut from. [current] is the list as it stands after the deletion, and the
 * entries are inserted front to back, which rebuilds the list it came from.
 * Entries that are already present are left alone.
 */
fun <T> reinsertedItems(current: List<T>, removed: List<Pair<T, Int>>): List<T> {
    if (removed.isEmpty()) return current
    val result = current.toMutableList()
    for ((item, index) in removed.sortedBy { it.second }) {
        if (item in result) continue
        result.add(index.coerceIn(0, result.size), item)
    }
    return result
}
