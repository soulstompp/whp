<?php
class P { function mk(): static { return new P; } function me(self $x): self { return $x; } }
class Q extends P {
  function pp(parent $x): parent { return $x; }
  function ss(self $x) { return get_class($x); }
  function st(): static { return new P; }
  function stq(): static { return new Q; }
  function sn(?self $x): ?static { return $x; }
  function su(self|int $x): static|int { return $x; }
  public self $prop; public ?parent $pp = null;
  static function make(): static { return new static; }
}
class R extends Q {}
echo "1: "; try { var_dump(get_class((new Q)->pp(new P))); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(get_class((new Q)->pp(new stdClass))); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump((new Q)->ss(new P)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump((new R)->ss(new R)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(get_class((new Q)->st())); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(get_class((new R)->stq())); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(get_class((new Q)->stq())); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump((new Q)->sn(5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { var_dump((new Q)->su("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump((new Q)->su([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { $q = new Q; $q->prop = new P; } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { $q = new Q; $q->pp = new Q; var_dump(get_class($q->pp)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { $q = new Q; $q->pp = new stdClass; } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(get_class(R::make())); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(get_class((new R)->mk())); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "16: "; try { var_dump(get_class((new R)->me(new Q))); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "17: "; try { var_dump((new R)->me(new stdClass)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { var_dump((new Q)->sn(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
