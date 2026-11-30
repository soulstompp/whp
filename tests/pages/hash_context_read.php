<?php
// HashContext::__unserialize() checking what it reads as PHP checks it: the five parts, the
// algorithm, the flags, the magic number, each field (with the code PHP names for it) and each
// state PHP takes, written back and hashed on.
function hx($s) { $o = ''; for ($i = 0; $i < strlen($s); $i++) { $o .= sprintf('%02x', ord($s[$i])); } return $o; }
function sh($v) { if (is_array($v)) { $o = []; foreach ($v as $k => $x) { $o[] = sh($x); } return '[' . implode(',', $o) . ']'; } if (is_string($v)) { return 's' . strlen($v) . ':' . hx($v); } return var_export($v, true); }
function pat($n, $s) { $o = ''; for ($i = 0; $i < $n; $i++) { $o .= chr(($i * 7 + $s) & 255); } return $o; }
function odd($a, $set, $data = 'abc') {
  $c = hash_init($a); hash_update($c, $data); $s = $c->__serialize();
  foreach ($set as $i => $v) { $s[2][$i] = $v; }
  $d = hash_init('md5'); hash_final($d);
  echo "$a ", json_encode($set), ": ";
  try { $d->__unserialize($s); } catch (\Throwable $e) { echo $e->getMessage(), "\n"; return; }
  $e = clone $d;
  echo hash_final($e), "\n";
  hash_update($d, 'xyz' . pat(40, 1));
  echo "  then ", sh($d->__serialize()[2]), "\n  ", hash_final($d), "\n";
}
odd('md5', [7 => 99, 22 => -5]); odd('md5', [0 => 0x1fffffff, 1 => 3]); odd('md5', [1 => 5]); odd('md5', [2 => PHP_INT_MAX]);
odd('md4', [4 => 0xfffffff8, 5 => 0]); odd('md4', [4 => 0xfffffff8, 5 => -1]);
odd('sha256', [8 => -8, 9 => -1]); odd('sha1', [5 => 0x7ffffff8]);
odd('sha512', [16 => -8, 17 => -1, 18 => 0]); odd('sha384', [16 => -8, 17 => -1, 18 => -1, 19 => -1]);
odd('ripemd160', [5 => 0xfffffff8]);
odd('md2', [3 => 259]); odd('md2', [0 => str_repeat('z', 48)]);
odd('sha3-256', [0 => str_repeat("\x11", 200)]); odd('sha3-512', [1 => 71]);
odd('whirlpool', [16 => str_repeat("\0", 28) . "\0\x07\xd0\x18"]);
odd('whirlpool', [16 => str_repeat("\0", 31) . "\x18", 0 => 5]);
odd('tiger192,3', [6 => 512 * 5, 7 => 0]); odd('tiger192,4', [6 => 100]); odd('tiger128,4', [6 => 0, 7 => 1]);
odd('gost', [16 => 24, 17 => 8]); odd('gost-crypto', [18 => 259]);
odd('haval128,3', [8 => 25]); odd('haval256,5', [8 => 0xfffffff8, 9 => 0]); odd('haval192,4', [9 => 7]);
odd('adler32', [0 => -1]); odd('adler32', [0 => 0xfff1fff1]); odd('crc32', [0 => 12345]); odd('crc32c', [0 => -1]); odd('fnv164', [0 => 5, 1 => -7]); odd('joaat', [0 => -9]);
odd('murmur3a', [1 => 0x78000005]); odd('murmur3a', [1 => 0x780000ff]); odd('murmur3a', [2 => 1000]); odd('murmur3a', [0 => -3]);
odd('murmur3c', [8 => 1000]); odd('murmur3c', [4 => 0x11223344, 7 => 0x55667703]);
odd('murmur3f', [8 => 1000]); odd('murmur3f', [4 => 0x11223344, 5 => 0x99, 6 => 0x55667703, 7 => 5]);
odd('xxh32', [1 => 7, 11 => 9]); odd('xxh32', [10 => 15]); odd('xxh32', [0 => -16]); odd('xxh32', [0 => 20]); odd('xxh32', [1 => 0], str_repeat('Q', 20));
odd('xxh64', [18 => 31]); odd('xxh64', [19 => 9, 20 => 10, 21 => 11]); odd('xxh64', [0 => 40]); odd('xxh64', [0 => -1, 1 => -1]);
function fresh() { $d = hash_init('sha1'); hash_final($d); return $d; }
$c = hash_init('md5'); hash_update($c, 'abc');
$s = $c->__serialize();
$cases = [];
$cases['ok'] = $s;
$cases['empty'] = [];
$t = $s; unset($t[4]); $cases['no members'] = $t;
$t = $s; unset($t[0]); $cases['no algo'] = $t;
$t = $s; $t[0] = 'nope'; $cases['bad algo'] = $t;
$t = $s; $t[0] = 'MD5'; $cases['upper algo'] = $t;
$t = $s; $t[0] = 5; $cases['int algo'] = $t;
$t = $s; $t[0] = 'xxh3'; $cases['xxh3'] = $t;
$t = $s; $t[0] = 'sha1'; $cases['other algo'] = $t;
$t = $s; $t[1] = 1; $cases['hmac'] = $t;
$t = $s; $t[1] = 2; $cases['flag 2'] = $t;
$t = $s; $t[1] = '0'; $cases['flag str'] = $t;
$t = $s; $t[3] = 3; $cases['magic 3'] = $t;
$t = $s; $t[3] = '2'; $cases['magic str'] = $t;
$t = $s; $t[4] = 5; $cases['member int'] = $t;
$t = $s; $t[2] = 'x'; $cases['state str'] = $t;
$t = $s; unset($t[2][22]); $cases['short state'] = $t;
$t = $s; $t[2][] = 0; $cases['long state'] = $t;
$t = $s; $t[2][6] = 'abc'; $cases['short buf'] = $t;
$t = $s; $t[2][6] = 5; $cases['buf int'] = $t;
$t = $s; $t[2][0] = '3'; $cases['count str'] = $t;
$t = $s; $t[2][0] = 3.0; $cases['count float'] = $t;
$t = $s; $t[2][0] = 1 << 40; $cases['count big'] = $t;
$t = $s; $t[2][1] = 5; $cases['hi 5'] = $t;
$t = $s; $t[2][2] = 1 << 40; $cases['word big'] = $t;
$t = $s; $t[2] = array_reverse($t[2], true); $cases['state order'] = $t;
$t = $s; $t[2]['a'] = 1; unset($t[2][22]); $cases['state key'] = $t;
$t = $s; $t[5] = 1; $cases['extra'] = $t;
$t = [4 => $s[4], 3 => $s[3], 2 => $s[2], 1 => $s[1], 0 => $s[0]]; $cases['reordered'] = $t;
foreach ($cases as $name => $data) {
    $d = fresh();
    echo "$name: ";
    try { $d->__unserialize($data); echo "took, ", hash_final($d), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
$d = fresh(); $d->__unserialize($s); try { $d->__unserialize($s); } catch (\Throwable $e) { echo "twice: ", get_class($e), ': ', $e->getMessage(), "\n"; }
$d = fresh(); try { $d->__unserialize([]); } catch (\Throwable $e) { echo "after fail: ", $e->getMessage(), "\n"; } try { var_dump($d); echo hash_final($d), "\n"; } catch (\Throwable $e) { echo "after fail final: ", get_class($e), ': ', $e->getMessage(), "\n"; }
$d = fresh(); var_dump($d); try { var_dump($d->__serialize()); } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
$d->__unserialize($s); var_dump($d); $e = clone $d; hash_update($e, 'def'); echo hash_final($e), ' ', md5('abcdef'), "\n";
$c = hash_init('md5'); hash_update($c, 'abc');
$s = $c->__serialize();
$cases = [];
$t = $s; $t[0] = 'MD5'; $t[3] = 3; $cases['upper magic'] = $t;
$t = $s; $t[0] = 'nope'; $t[1] = 'x'; $cases['bad algo + flag str'] = $t;
$t = $s; $t[0] = 'nope'; $t[3] = 'x'; $cases['bad algo + magic str'] = $t;
$t = $s; $t[0] = 'nope'; $t[4] = 'x'; $cases['bad algo + members str'] = $t;
$t = $s; $t[0] = 'nope'; unset($t[2]); $cases['bad algo + no state'] = $t;
$t = $s; $t[1] = 1; $t[3] = 3; $cases['hmac + magic'] = $t;
$t = $s; $t[0] = 'nope'; $t[1] = 1; $cases['bad algo + hmac'] = $t;
$t = $s; unset($t[2]); $cases['no state'] = $t;
$t = $s; $t[2] = null; $cases['null state'] = $t;
$t = $s; $t[4] = ['x' => 1]; $t[3] = 3; $cases['members + magic'] = $t;
$t = $s; $t[0] = 'xxh3'; $t[3] = 2; $cases['xxh3 2'] = $t;
$t = $s; $t[0] = 'sha3-256'; $t[3] = 100; $cases['sha3 md5data'] = $t;
$t = $s; $t[0] = 'snefru'; $cases['snefru'] = $t;
$t = $s; $t[0] = "md5\0"; $cases['nul'] = $t;
$t = $s; $t[0] = ' md5'; $cases['space'] = $t;
$t = ['0' => $s[0], '1' => $s[1], '2' => $s[2], '3' => $s[3], '4' => $s[4]]; $cases['string keys'] = $t;
$t = $s; $t[2][0] = true; $cases['bool count'] = $t;
$t = $s; $t[2][0] = null; $cases['null count'] = $t;
$t = $s; $t[2][6] = str_repeat('z', 65); $cases['long buf'] = $t;
$t = $s; $t[2][2] = PHP_INT_MAX; $cases['max word'] = $t;
$t = $s; $t[2][2] = PHP_INT_MIN; $cases['min word'] = $t;
$t = $s; $t[2][2] = -1732584193 - 0x100000000 ; $cases['wrapped word'] = $t;
$t = $s; $t[2][1] = 3; $cases['hi 3'] = $t;
foreach ($cases as $name => $data) {
    $d = hash_init('sha1'); hash_final($d);
    echo "$name: ";
    try { $d->__unserialize($data); echo "took, ", hash_final($d), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
$d = hash_init('md5'); hash_final($d); $t = $s; $t[2][2] = PHP_INT_MAX; $d->__unserialize($t); var_dump($d->__serialize()[2][2]);
$d = hash_init('md5'); hash_final($d); $t = $s; $t[2][7] = 99; $d->__unserialize($t); var_dump($d->__serialize()[2][7]); hash_update($d, str_repeat('q', 64)); var_dump($d->__serialize()[2][7]);
foreach (hash_algos() as $a) {
  if (in_array($a, ['xxh3', 'xxh128', 'snefru', 'snefru256'])) continue;
  $c = hash_init($a); hash_update($c, 'abc');
  $s = $c->__serialize();
  $codes = [];
  foreach ($s[2] as $i => $v) {
    $t = $s; $t[2][$i] = [];
    $d = hash_init('md5'); hash_final($d);
    try { $d->__unserialize($t); $codes[] = "$i:took"; } catch (\Throwable $e) { preg_match('/code (-?\d+)/', $e->getMessage(), $m); $codes[] = "$i:" . ($m[1] ?? $e->getMessage()); }
  }
  echo "$a ", count($s[2]), " ", implode(' ', $codes), "\n";
}
function try1($a, $i, $v, $data = 'abc') {
  $c = hash_init($a); hash_update($c, $data); $s = $c->__serialize(); $s[2][$i] = $v;
  $d = hash_init('md5'); hash_final($d);
  try { $d->__unserialize($s); $back = $d->__serialize()[2][$i]; echo "$a [$i]=", var_export($v, true), ": took, back ", var_export($back, true), ", ", hash_final($d), "\n"; } catch (\Throwable $e) { echo "$a [$i]=", var_export($v, true), ": ", $e->getMessage(), "\n"; }
}
try1('tiger192,3', 9, 256); try1('tiger192,4', 9, 256); try1('tiger192,3', 9, -1);
try1('xxh64', 18, 31); try1('xxh64', 18, 32); try1('xxh64', 18, 256);
try1('xxh32', 10, 256);
try1('md4', 4, 0xfffffff8); try1('haval128,3', 8, 25); 
try1('sha512', 17, 5);
try1('murmur3a', 1, 0x78000005); try1('murmur3a', 1, 0x78000007); try1('murmur3a', 1, 0x780000ff);
try1('sha3-256', 1, 256 + 3);
try1('md2', 3, 256 + 3);
try1('gost', 18, 256 + 3);
try1('whirlpool', 17, 256 + 3);
try1('xxh32', 1, 7); try1('xxh32', 11, 9);
try1('xxh64', 19, 9); try1('xxh64', 20, 9);
try1('adler32', 0, -1); try1('adler32', 0, 0x0000fff5);
