<?php
namespace A;
function call() { return strlen("abc"); }
echo "1: ", call(), " (A\\strlen not yet declared: global)\n";
for ($i = 0; $i < 2; $i++) {
    echo "2.$i: ", strlen("abcd"), "\n";
    if ($i == 0) { function strlen($s) { return "A\\strlen"; } } // refused here
}
echo "3: ", call(), " (same call site in call(), after A\\strlen declared)\n";
echo "4: ", strlen("ab"), " (new call site)\n";
echo "5: ", \strlen("ab"), "\n";
for ($i = 0; $i < 2; $i++) {
    echo "6.$i: ", str_pad("a", 2, "-"), "\n";
    if ($i == 0) { function str_pad($s, $n, $p) { return "A\\str_pad"; } }
}
function fresh() { return str_pad("b", 2, "-"); }
echo "7: ", fresh(), " (call site first reached after the declaration)\n";
