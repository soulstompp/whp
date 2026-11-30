<?php
class AA implements ArrayAccess {
    public $d = [];
    function offsetExists($o): bool { echo "[exists ", var_export($o, true), "]"; return $o === 'one' ? 1 : isset($this->d[$o]); }
    function offsetGet($o): mixed { echo "[get ", var_export($o, true), "]"; return $this->d[$o] ?? null; }
    function offsetSet($o, $v): void { echo "[set ", var_export($o, true), "]"; if ($o === null) $this->d[] = $v; else $this->d[$o] = $v; }
    function offsetUnset($o): void { echo "[unset ", var_export($o, true), "]"; unset($this->d[$o]); }
}
$a = new AA;
$a['arr'] = ['x' => 1, 'y' => null];
$a['nul'] = null;
$a['zero'] = 0;
echo "1: "; echo $a['arr']['x'], "\n";
echo "2: "; var_dump(isset($a['arr']['x']));
echo "3: "; var_dump(isset($a['arr']['y']));
echo "4: "; var_dump(isset($a['nope']['x']));
echo "5: "; var_dump(empty($a['arr']['x']));
echo "6: "; var_dump($a['arr']['x'] ?? 'd');
echo "7: "; var_dump($a['nope']['x'] ?? 'd');
echo "8: "; var_dump(isset($a['nul']));
echo "9: "; var_dump(empty($a['nul']));
echo "10: "; var_dump($a['nul'] ?? 'd');
echo "12: "; var_dump(empty($a['zero']));
echo "13: "; $i = new AA; $a['in'] = $i; echo "\n";
echo "15: "; echo $a['in']['deep'], "\n";
echo "16: "; var_dump(isset($a['in']['deep']));
echo "18: "; unset($a['nope']); echo "\n";
echo "19: "; $o = new stdClass; $o->p = $a; echo $o->p['zero'], "\n";
echo "20: "; $o->p['w'] = 1; echo "\n";
echo "21: "; var_dump(isset($o->p['w']));
echo "22: "; function f($x) { return $x; } echo f($a['zero']), "\n";
echo "23: "; var_dump(array_key_exists('zero', $a->d));
echo "24: "; foreach ([$a] as $e) { echo $e['zero']; } echo "\n";
echo "25: "; var_dump(isset($a));
echo "26: "; echo count($a->d), "\n";
