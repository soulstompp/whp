<?php
#[AllowDynamicProperties] class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
echo "1: "; $a = new D(1); unset($a); echo "after\n";
echo "2: "; $b = new D(2); $b = null; echo "after\n";
echo "3: "; $c = new D(3); $c = new D(33); echo "after\n";
echo "4: "; new D(4); echo "after\n";
echo "5: "; function f() { $l = new D(5); echo "in "; } f(); echo "after\n";
echo "6: "; function g() { return new D(6); } g(); echo "after\n";
echo "7: "; $x = g(); echo "held "; $x = 1; echo "after\n";
echo "8: "; $d = new D(8); $e = $d; unset($d); echo "mid "; unset($e); echo "after\n";
echo "9: "; $arr = [new D(91), new D(92), new D(93)]; unset($arr); echo "after\n";
echo "10: "; $arr = [new D(101), new D(102)]; $arr = []; echo "after\n";
echo "11: "; $o = new D(11); $o->a = new D(111); $o->b = new D(112); unset($o); echo "after\n";
echo "12: "; $cyc = new D(12); $cyc->self = $cyc; unset($cyc); echo "after "; echo gc_collect_cycles(), " gc\n";
echo "13: "; function h() { $t = new D(13); return "ret"; } echo h(), "\n";
echo "14: "; echo (new D(14))->n, " after\n";
// 15: in obj_destruct_later.php
echo "16: "; foreach ([1, 2] as $i) { $loop = new D("16.$i"); } echo "after "; unset($loop); echo "\n";
echo "17: "; $p = new D(17); $p->__destruct(); echo "manual "; unset($p); echo "after\n";
echo "18: "; class DE extends D { function __destruct() { echo "DE "; parent::__destruct(); } } $de = new DE(18); unset($de); echo "after\n";
echo "19: "; class DT { function __construct() { echo "ctor "; throw new Exception("ct"); } function __destruct() { echo "dtor "; } } try { new DT; } catch (Exception $e) { echo "caught "; } echo "after\n";
echo "20: "; $r = new D(20); $ref = &$r; unset($r); echo "mid "; unset($ref); echo "after\n";
// 21: in obj_destruct_later.php
echo "22: "; $res = [new D(22)][0]->n; echo "after\n";
echo "23: "; $q = new D(23); $q = $q; echo "same "; unset($q); echo "after\n";
echo "24: "; $s = new D(24); $s = "string"; echo "after\n";
echo "25: "; $arr = ['x' => new D(25)]; unset($arr['x']); echo "after\n";
echo "26: "; $arr = [new D(261), new D(262)]; array_pop($arr); echo "popped "; $arr = null; echo "after\n";
// 27: in obj_destruct_later.php
echo "28: "; class DN { function __destruct() { echo "~DN "; } } class DO_ { public $inner; function __construct() { $this->inner = new DN; } function __destruct() { echo "~DO "; } } $dd = new DO_; unset($dd); echo "after\n";
echo "29: "; $m = new D(29); $m2 = $m; $m = new D(290); echo "reassigned "; unset($m2); echo "mid "; unset($m); echo "after\n";
echo "30: "; function rt() { $v = new D(30); return $v; } $kept = rt(); echo "kept "; unset($kept); echo "after\n";
echo "31: "; $list = [new D(311), new D(312)]; foreach ($list as $item) {} unset($list); echo "item-holds "; unset($item); echo "after\n";
echo "32: "; $sw = new D(32); [$sw] = [5]; echo "after\n";
// 33: in obj_destruct_later.php
echo "34: "; class DR { function __destruct() { echo "~DR "; $GLOBALS['resurrect'] = $this; } } $dr = new DR; unset($dr); echo "mid "; unset($resurrect); echo "after\n";
echo "35: "; $tern = true ? new D(35) : null; $tern = null; echo "after\n";
echo "36: "; $s1 = new D('36a'); $s2 = new D('36b'); [$s1, $s2] = [$s2, $s1]; echo "swapped "; unset($s1); echo "mid "; unset($s2); echo "after\n";
echo "end\n";
