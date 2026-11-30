<?php
// What a value becomes on its way out of SQLite: the engine's own arithmetic and text, and PHP's
// types; and PHP's values going in through execute(), each bound as text.
$p = new PDO('sqlite::memory:');
foreach (['0.1 + 0.2', '1.0 / 3', '1e308 * 10', '-1e308 * 10', '9223372036854775807', '9223372036854775807 + 1',
          '-9223372036854775808', '2 / 3', '7 % 3', "'12' + 1", "'1e3' + 0", "'abc' + 1", '100000000000000000000', '1.0', '1e15', '1e16',
          '123456789012345678', '0.1', "printf('%.20f', 0.1)", "printf('%g', 1e100)", "printf('%!.20g', 0.1)", "round(2.5)", "round(-2.5)", "round(1.005, 2)",
          "cast(1.9 as int)", "cast('x' as real)", "upper('é')", "lower('ÉA')", "length('é')", "length(x'00ff')", "hex('é')", "'a' || null",
          "typeof(1.0)", "sqrt(2)", "pow(2, 0.5)", "pi()", "1/0", "1.0/0", "zeroblob(3)", "json_object('a', 1.5, 'b', null)",
          "date('2026-11-26', '+1 month')", "strftime('%j', '2026-11-26')", "random() = random()", "'A' = 'a'", "'A' like 'a'", "instr('héllo', 'l')",
          "substr('héllo', 2, 2)", "quote(0.1)", "quote(x'00')", "1e-7", "-0.0", "0.0 = -0.0", "(0.1 + 0.2) || ''", "1.5 || ''", "100.0 || ''", "1e15 + 0.3",
          "cast(0.1 + 0.2 as text)", "2.0 / 3 || ''"] as $e) {
    try { $v = $p->query("select $e")->fetchColumn(); echo str_pad($e, 34), ' '; var_dump($v); }
    catch (Throwable $t) { echo str_pad($e, 34), ' ', get_class($t), ': ', $t->getMessage(), "\n"; }
}
echo "-- PHP values going in through execute\n";
foreach ([PHP_INT_MAX, PHP_INT_MIN, 0.1, 1e100, -0.0, 1.0, 1.5e-7, true, false, null, "0x1A", "007", "", " 12 "] as $v) {
    $s = $p->prepare('select ?, typeof(?)');
    $s->execute([$v, $v]);
    echo str_pad(var_export($v, true), 30), ' ', implode(' | ', $s->fetch(PDO::FETCH_NUM)), "\n";
}
