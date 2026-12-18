# The "shape" of a JSON response: its keys and the type of every value, without the values.
# Used by scenarios/contract.sh to freeze what the storefront API answers.
#
#   shape        object -> {key: shape}; array -> [merged shape of all items] ([] when empty];
#                scalar -> "string" | "number" | "boolean" | "null"
#   problems     what a frozen shape has that a new response lacks (a key that went missing, a value
#                of another type, an object that is no longer one). A key the new response adds is fine
#                (the contract only grows in 1.x). "null" matches any type, because a sample may lack
#                data; an empty array in either side matches anything.

def merge($a; $b):
  if $a == null then $b
  elif $b == null then $a
  elif ($a | type) == "object" and ($b | type) == "object" then
    reduce (($a | keys) + ($b | keys) | unique)[] as $k ({}; .[$k] = merge($a[$k]; $b[$k]))
  elif ($a | type) == "array" and ($b | type) == "array" then
    if ($a | length) == 0 then $b elif ($b | length) == 0 then $a else [merge($a[0]; $b[0])] end
  elif ($a | type) == "string" and ($b | type) == "string" then
    if $a == "null" then $b elif $b == "null" then $a
    else ([$a, $b] | map(split("|")) | add | unique | join("|")) end
  else "mixed" end;

def shape:
  if type == "object" then map_values(shape)
  elif type == "array" then (map(shape) | reduce .[] as $s (null; merge(.; $s))) as $m | (if $m == null then [] else [$m] end)
  else type end;

def problems($f; $n; $p):
  if ($f | type) == "object" then
    if ($n | type) != "object" then ["\($p) is no longer an object"]
    else [$f | to_entries[] | . as $e
          | if ($n | has($e.key)) then problems($e.value; $n[$e.key]; "\($p).\($e.key)")
            else ["\($p).\($e.key) is missing"] end] | add // [] end
  elif ($f | type) == "array" then
    if ($f | length) == 0 or (($n | type) == "array" and ($n | length) == 0) then []
    elif ($n | type) != "array" then ["\($p) is no longer a list"]
    else problems($f[0]; $n[0]; "\($p)[]") end
  elif $f == "null" or $n == "null" then []
  elif ($n | type) != "string" then ["\($p) changed from \($f) to a nested value"]
  elif (($n | split("|")) - ($f | split("|"))) | length == 0 then []
  else ["\($p) changed type: \($f) -> \($n)"] end;
