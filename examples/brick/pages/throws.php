<?php require __DIR__ . '/lines.php';
// What the catalogue throws: no theme, one theme too many, and a search's count given as a word.

/** What $e says: its class and its message, up to the file and line a TypeError was called from. */
function said(string $what, Throwable $e): void
{
    echo $what, ': ', get_class($e), ': ', explode(', called in', $e->getMessage())[0], "\n";
}

$catalogue = catalogue();
try {
    $catalogue->sets_by_themes(2010, []);
    echo "no theme: no throw\n";
} catch (Throwable $e) {
    said('no theme', $e);
}
try {
    $catalogue->sets_by_themes(2010, [1, 22, 50, 112, 126, 147, 155, 158, 186, 204, 206, 233, 246, 252, 254, 258, 263, 264, 269, 270, 52]);
    echo "twenty-one themes: no throw\n";
} catch (Throwable $e) {
    said('twenty-one themes', $e);
}
try {
    $catalogue->search_parts('technic beam', 'ten');
    echo "a count as a word: no throw\n";
} catch (Throwable $e) {
    said('a count as a word', $e);
}
