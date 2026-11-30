<?php
// The preg_* functions as a template uses them: a router, slugs, a tag filter, a word count.
$routes = [
    '#^/post/(?<id>\d+)$#' => 'post',
    '#^/user/(?<name>[\w.-]+)/?$#' => 'user',
    '#^/tag/(?<tag>\p{L}+)$#u' => 'tag',
];
foreach (['/post/42', '/user/kenny/', '/tag/café', '/post/x', '/user/a.b-c'] as $path) {
    $hit = 'none';
    foreach ($routes as $re => $name) {
        if (preg_match($re, $path, $m)) {
            $named = [];
            foreach ($m as $k => $v) {
                if (is_string($k)) {
                    $named[$k] = $v;
                }
            }
            $hit = $name . ' ' . json_encode($named);
            break;
        }
    }
    echo "$path => $hit\n";
}
function slug($title) {
    $s = strtolower(trim($title));
    $s = preg_replace('/[^a-z0-9]+/', '-', $s);
    return trim($s, '-');
}
foreach (['Hello, World!', '  PHP 8.5: the pipe |> operator  ', 'Ünïcode stays out'] as $t) {
    echo slug($t), "\n";
}
?>
<ul>
<?php foreach (preg_split('/\s*,\s*/', 'red, green ,blue,,  violet', -1, PREG_SPLIT_NO_EMPTY) as $c): ?>
  <li class="<?= preg_replace('/\W/', '', $c) ?>"><?= ucfirst($c) ?></li>
<?php endforeach; ?>
</ul>
<?php
$text = "The quick brown fox — jumps over the lazy dog. Twice: the DOG!";
echo preg_match_all('/\b\w+\b/u', $text), " words\n";
echo preg_match_all('/\bthe\b/i', $text, $m, PREG_OFFSET_CAPTURE), ' ', json_encode($m), "\n";
echo preg_replace('/\b(\w)(\w*)\b/', '$2$1ay', 'pig latin here'), "\n";
echo preg_replace('~<(/?)(b|i)>~i', '[$1$2]', 'a <b>bold</B> and <i>it</i>'), "\n";
echo json_encode(preg_grep('/^\d{4}-\d\d-\d\d$/', ['2026-11-28', '28/11/2026', '1999-01-01'])), "\n";
echo preg_replace('/(?<=\d)(?=(\d{3})+$)/', ',', '1234567'), "\n";
echo json_encode(preg_split('/(?<=[.!?])\s+/', 'One. Two! Three? Four')), "\n";
printf("%s\n", preg_quote('Price: $5.00 (approx.)', '/'));
