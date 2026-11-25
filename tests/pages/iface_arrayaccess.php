<?php
class AA implements ArrayAccess {
    public $d = [];
    function offsetExists($o): bool { echo "[exists ", var_export($o, true), "]"; return isset($this->d[$o]); }
    function offsetGet($o): mixed { echo "[get ", var_export($o, true), "]"; return $this->d[$o] ?? null; }
    function offsetSet($o, $v): void { echo "[set ", var_export($o, true), "=", var_export($v, true), "]"; if ($o === null) $this->d[] = $v; else $this->d[$o] = $v; }
    function offsetUnset($o): void { echo "[unset ", var_export($o, true), "]"; unset($this->d[$o]); }
}
$a = new AA;
echo "1: "; $a['k'] = 1; echo "\n";
echo "2: "; $a[] = 2; echo "\n";
echo "3: "; echo $a['k'], "\n";
echo "4: "; var_dump(isset($a['k']));
echo "5: "; var_dump(isset($a['zz']));
echo "6: "; var_dump(empty($a['k']));
echo "7: "; var_dump(empty($a['zz']));
echo "8: "; var_dump($a['k'] ?? 'dflt');
echo "9: "; var_dump($a['zz'] ?? 'dflt');
echo "10: "; unset($a['k']); echo "\n";
echo "11: "; $a['n'] = 5; $a['n'] += 3; echo "\n";
echo "15: "; $a['s'] = 'x'; $a['s'] .= 'y'; echo "\n";
echo "16: "; $a['q'] ??= 'Q'; echo "\n";
echo "17: "; $a['q'] ??= 'R'; echo "\n";
echo "18: "; $y = ($a['w'] = 9); var_dump($y);
echo "20: "; var_dump(isset($a['k'], $a['n']));
echo "21: "; $k = 'n'; echo $a[$k], "\n";
echo "22: "; echo "v={$a['n']}\n";
echo "23: "; $b = ['o' => $a]; echo $b['o']['n'], "\n";
echo "24: "; var_dump(isset($b['o']['n']));
echo "25: "; $b['o']['z'] = 3; echo "\n";
echo "26: "; [$p, $q] = $a; var_dump($p, $q);
echo "27: "; ['n' => $r] = $a; var_dump($r);
echo "28: "; var_dump($a[0]);
echo "29: "; var_dump($a['n'] === 8);
