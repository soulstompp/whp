<?php
// Named arguments, spreads and variadics under strict types
declare(strict_types=1);
function i(int $a, float $b = 1.5, string ...$s) { return [$a, $b, $s]; }
echo "1: "; try { var_dump(i(b: 2, a: 1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(i(1, 2, "x", 5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(i(...['a' => "1"])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(i(1, k: "z", j: 3)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(str_repeat(times: "2", string: "a")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(str_pad("a", 3, pad_type: STR_PAD_LEFT)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(round(...[2.5, 'precision' => 0])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump(i(...[1, 2.0, "a", "b"])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
