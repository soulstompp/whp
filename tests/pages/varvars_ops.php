<?php
function j($v) { return var_export($v, true); }
echo "1: "; $n = 'v1'; $v1 = 1; echo j(isset($$n)), "\n";
echo "2: "; $n = 'nope2'; echo j(isset($$n)), "\n";
echo "3: "; $n = 'v3'; $v3 = null; echo j(isset($$n)), "\n";
echo "4: "; $n = 'v4'; $v4 = ['k' => 1]; echo j(isset($$n['k'])), j(isset(${$n}['k'])), j(isset($$n['z'])), "\n";
echo "5: "; $n = 'v5'; $v5 = 1; unset($$n); echo j(isset($v5)), "\n";
echo "6: "; $n = 'v6'; $v6 = [1, 2]; unset($$n[0]); echo j($v6), "\n";
echo "7: "; $n = 'nope7'; unset($$n); echo "ok\n";
echo "8: "; $n = 'nope8'; echo $$n ?? 'dflt', "\n";
echo "9: "; $n = 'v9'; $v9 = 'set'; echo $$n ?? 'dflt', "\n";
echo "10: "; $n = 'v10'; $$n ??= 'made'; $$n ??= 'again'; echo $v10, "\n";
echo "11: "; $n = 'v11'; echo j(empty($$n)), "\n";
echo "12: "; $n = 'v12'; $v12 = '0'; echo j(empty($$n)), "\n";
echo "15: "; $n = 'v15'; $v15 = 'ab'; $$n .= 'c'; $$n .= 'd'; echo $v15, "\n";
echo "16: "; $n = 'v16'; $v16 = '5'; $$n++; echo j($v16), "\n";
echo "17: "; $n = 'v17'; $v17 = 1.5; ++$$n; echo j($v17), "\n";
echo "18: "; $n = 'v18'; $v18 = [1]; $$n[0]++; echo j($v18), "\n";
echo "19: "; $a = 'b'; $b = 'v19'; echo j(isset($$$a)), "\n";
echo "20: "; $x = ['k' => 'v20']; $v20 = 1; echo j(isset(${$x['k']})), "\n";
echo "21: "; $x = 'nope21'; echo j(isset(${$x}[0])), "\n";
echo "22: "; $n = 'v22'; $v22 = 1; $c = $$n++ + $$n; echo $c, "\n";
echo "23: "; $n = 'v23'; unset($n); echo j(isset($$n)), "\n";
