<?php
// HashContext's state written and read back: __serialize() for every algorithm PHP serializes,
// over pieces that fill its buffer every way, then __unserialize() into a finished context, the
// copy hashing on as the original does; and the contexts PHP does not serialize.
function hx(string $s): string
{
    $o = '';
    for ($i = 0; $i < strlen($s); $i++) {
        $o .= sprintf('%02x', ord($s[$i]));
    }
    return $o;
}
function sh($v): string
{
    if (is_array($v)) {
        $o = [];
        foreach ($v as $x) {
            $o[] = sh($x);
        }
        return '[' . implode(',', $o) . ']';
    }
    if (is_string($v)) {
        return 's' . strlen($v) . ':' . hx($v);
    }
    return var_export($v, true);
}
function pat(int $n, int $s): string
{
    $o = '';
    for ($i = 0; $i < $n; $i++) {
        $o .= chr(($i * 7 + $s) & 255);
    }
    return $o;
}
$seqs = [
    'abc' => ['abc'], 'empty' => [], 'A70' => [str_repeat('A', 70)],
    'BCD' => [str_repeat('B', 10), str_repeat('C', 60), str_repeat('D', 200)],
    'E64' => [str_repeat('E', 64)], 'p130' => [pat(130, 1)],
    'p7s' => [], 'big' => [pat(300, 3), pat(5, 9)], 'x A16' => ['x', str_repeat('A', 16)],
    'A1..15' => [str_repeat('A', 15)], 'z17' => [str_repeat("\0", 16) . 'x'], 'r136' => [pat(136, 5), pat(8, 2)],
];
for ($i = 0; $i < 41; $i++) {
    $seqs['p7s'][] = pat(7, $i);
}
foreach (hash_algos() as $a) {
    if (in_array($a, ['xxh3', 'xxh128', 'snefru', 'snefru256'])) {
        continue;
    }
    foreach ($seqs as $name => $parts) {
        $c = hash_init($a);
        foreach ($parts as $p) {
            hash_update($c, $p);
        }
        $s = $c->__serialize();
        echo "$a $name: ", sh($s), "\n";
        $d = hash_init('md5');
        hash_final($d);
        $d->__unserialize($s);
        $e = clone $d;
        hash_update($c, 'more' . pat(70, 4));
        hash_update($d, 'more' . pat(70, 4));
        echo '  again: ', hash_final($c) === hash_final($d) ? 'same' : 'differs', ' ', hash_final($e), "\n";
    }
}

foreach (['xxh3', 'xxh128'] as $a) {
    $c = hash_init($a);
    hash_update($c, 'abc');
    try {
        $c->__serialize();
    } catch (Exception $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
$c = hash_init('md5', HASH_HMAC, 'key');
try {
    $c->__serialize();
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
hash_final($c);
try {
    $c->__serialize();
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
$c = hash_init('sha1');
hash_final($c);
try {
    $c->__serialize();
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
foreach ([0, 2, 6, -2] as $f) {
    $c = hash_init('md5', $f);
    hash_update($c, 'abc');
    $s = $c->__serialize();
    echo "flags $f: ", $s[1], ' ', $s[3], ' ', count($s[4]), "\n";
}
$c = hash_init('md5');
hash_update($c, 'abc');
$d = hash_init('sha256');
hash_final($d);
var_dump($d);
$d->__unserialize($c->__serialize());
var_dump($d);
echo hash_final($d), ' ', md5('abc'), "\n";
try {
    $c->__unserialize($c->__serialize());
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
