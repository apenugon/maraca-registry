(function(scope){
'use strict';

function F(arity, fun, wrapper) {
  wrapper.a = arity;
  wrapper.f = fun;
  return wrapper;
}

function F2(fun) {
  return F(2, fun, function(a) { return function(b) { return fun(a,b); }; })
}
function F3(fun) {
  return F(3, fun, function(a) {
    return function(b) { return function(c) { return fun(a, b, c); }; };
  });
}
function F4(fun) {
  return F(4, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return fun(a, b, c, d); }; }; };
  });
}
function F5(fun) {
  return F(5, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return fun(a, b, c, d, e); }; }; }; };
  });
}
function F6(fun) {
  return F(6, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return function(f) {
    return fun(a, b, c, d, e, f); }; }; }; }; };
  });
}
function F7(fun) {
  return F(7, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return function(f) {
    return function(g) { return fun(a, b, c, d, e, f, g); }; }; }; }; }; };
  });
}
function F8(fun) {
  return F(8, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return function(f) {
    return function(g) { return function(h) {
    return fun(a, b, c, d, e, f, g, h); }; }; }; }; }; }; };
  });
}
function F9(fun) {
  return F(9, fun, function(a) { return function(b) { return function(c) {
    return function(d) { return function(e) { return function(f) {
    return function(g) { return function(h) { return function(i) {
    return fun(a, b, c, d, e, f, g, h, i); }; }; }; }; }; }; }; };
  });
}

function A2(fun, a, b) {
  return fun.a === 2 ? fun.f(a, b) : fun(a)(b);
}
function A3(fun, a, b, c) {
  return fun.a === 3 ? fun.f(a, b, c) : fun(a)(b)(c);
}
function A4(fun, a, b, c, d) {
  return fun.a === 4 ? fun.f(a, b, c, d) : fun(a)(b)(c)(d);
}
function A5(fun, a, b, c, d, e) {
  return fun.a === 5 ? fun.f(a, b, c, d, e) : fun(a)(b)(c)(d)(e);
}
function A6(fun, a, b, c, d, e, f) {
  return fun.a === 6 ? fun.f(a, b, c, d, e, f) : fun(a)(b)(c)(d)(e)(f);
}
function A7(fun, a, b, c, d, e, f, g) {
  return fun.a === 7 ? fun.f(a, b, c, d, e, f, g) : fun(a)(b)(c)(d)(e)(f)(g);
}
function A8(fun, a, b, c, d, e, f, g, h) {
  return fun.a === 8 ? fun.f(a, b, c, d, e, f, g, h) : fun(a)(b)(c)(d)(e)(f)(g)(h);
}
function A9(fun, a, b, c, d, e, f, g, h, i) {
  return fun.a === 9 ? fun.f(a, b, c, d, e, f, g, h, i) : fun(a)(b)(c)(d)(e)(f)(g)(h)(i);
}




// EQUALITY

function _Utils_eq(x, y)
{
	for (
		var pair, stack = [], isEqual = _Utils_eqHelp(x, y, 0, stack);
		isEqual && (pair = stack.pop());
		isEqual = _Utils_eqHelp(pair.a, pair.b, 0, stack)
		)
	{}

	return isEqual;
}

function _Utils_eqHelp(x, y, depth, stack)
{
	if (x === y)
	{
		return true;
	}

	if (typeof x !== 'object' || x === null || y === null)
	{
		typeof x === 'function' && _Debug_crash(5);
		return false;
	}

	if (depth > 100)
	{
		stack.push(_Utils_Tuple2(x,y));
		return true;
	}

	/**_UNUSED/
	if (x.$ === 'Set_elm_builtin')
	{
		x = $elm$core$Set$toList(x);
		y = $elm$core$Set$toList(y);
	}
	if (x.$ === 'RBNode_elm_builtin' || x.$ === 'RBEmpty_elm_builtin')
	{
		x = $elm$core$Dict$toList(x);
		y = $elm$core$Dict$toList(y);
	}
	//*/

	/**/
	if (x.$ < 0)
	{
		x = $elm$core$Dict$toList(x);
		y = $elm$core$Dict$toList(y);
	}
	//*/

	for (var key in x)
	{
		if (!_Utils_eqHelp(x[key], y[key], depth + 1, stack))
		{
			return false;
		}
	}
	return true;
}

var _Utils_equal = F2(_Utils_eq);
var _Utils_notEqual = F2(function(a, b) { return !_Utils_eq(a,b); });



// COMPARISONS

// Code in Generate/JavaScript.hs, Basics.js, and List.js depends on
// the particular integer values assigned to LT, EQ, and GT.

function _Utils_cmp(x, y, ord)
{
	if (typeof x !== 'object')
	{
		return x === y ? /*EQ*/ 0 : x < y ? /*LT*/ -1 : /*GT*/ 1;
	}

	/**_UNUSED/
	if (x instanceof String)
	{
		var a = x.valueOf();
		var b = y.valueOf();
		return a === b ? 0 : a < b ? -1 : 1;
	}
	//*/

	/**/
	if (typeof x.$ === 'undefined')
	//*/
	/**_UNUSED/
	if (x.$[0] === '#')
	//*/
	{
		return (ord = _Utils_cmp(x.a, y.a))
			? ord
			: (ord = _Utils_cmp(x.b, y.b))
				? ord
				: _Utils_cmp(x.c, y.c);
	}

	// traverse conses until end of a list or a mismatch
	for (; x.b && y.b && !(ord = _Utils_cmp(x.a, y.a)); x = x.b, y = y.b) {} // WHILE_CONSES
	return ord || (x.b ? /*GT*/ 1 : y.b ? /*LT*/ -1 : /*EQ*/ 0);
}

var _Utils_lt = F2(function(a, b) { return _Utils_cmp(a, b) < 0; });
var _Utils_le = F2(function(a, b) { return _Utils_cmp(a, b) < 1; });
var _Utils_gt = F2(function(a, b) { return _Utils_cmp(a, b) > 0; });
var _Utils_ge = F2(function(a, b) { return _Utils_cmp(a, b) >= 0; });

var _Utils_compare = F2(function(x, y)
{
	var n = _Utils_cmp(x, y);
	return n < 0 ? $elm$core$Basics$LT : n ? $elm$core$Basics$GT : $elm$core$Basics$EQ;
});


// COMMON VALUES

var _Utils_Tuple0 = 0;
var _Utils_Tuple0_UNUSED = { $: '#0' };

function _Utils_Tuple2(a, b) { return { a: a, b: b }; }
function _Utils_Tuple2_UNUSED(a, b) { return { $: '#2', a: a, b: b }; }

function _Utils_Tuple3(a, b, c) { return { a: a, b: b, c: c }; }
function _Utils_Tuple3_UNUSED(a, b, c) { return { $: '#3', a: a, b: b, c: c }; }

function _Utils_chr(c) { return c; }
function _Utils_chr_UNUSED(c) { return new String(c); }


// RECORDS

function _Utils_update(oldRecord, updatedFields)
{
	var newRecord = {};

	for (var key in oldRecord)
	{
		newRecord[key] = oldRecord[key];
	}

	for (var key in updatedFields)
	{
		newRecord[key] = updatedFields[key];
	}

	return newRecord;
}


// APPEND

var _Utils_append = F2(_Utils_ap);

function _Utils_ap(xs, ys)
{
	// append Strings
	if (typeof xs === 'string')
	{
		return xs + ys;
	}

	// append Lists
	if (!xs.b)
	{
		return ys;
	}
	var root = _List_Cons(xs.a, ys);
	xs = xs.b
	for (var curr = root; xs.b; xs = xs.b) // WHILE_CONS
	{
		curr = curr.b = _List_Cons(xs.a, ys);
	}
	return root;
}



var _List_Nil = { $: 0 };
var _List_Nil_UNUSED = { $: '[]' };

function _List_Cons(hd, tl) { return { $: 1, a: hd, b: tl }; }
function _List_Cons_UNUSED(hd, tl) { return { $: '::', a: hd, b: tl }; }


var _List_cons = F2(_List_Cons);

function _List_fromArray(arr)
{
	var out = _List_Nil;
	for (var i = arr.length; i--; )
	{
		out = _List_Cons(arr[i], out);
	}
	return out;
}

function _List_toArray(xs)
{
	for (var out = []; xs.b; xs = xs.b) // WHILE_CONS
	{
		out.push(xs.a);
	}
	return out;
}

var _List_map2 = F3(function(f, xs, ys)
{
	for (var arr = []; xs.b && ys.b; xs = xs.b, ys = ys.b) // WHILE_CONSES
	{
		arr.push(A2(f, xs.a, ys.a));
	}
	return _List_fromArray(arr);
});

var _List_map3 = F4(function(f, xs, ys, zs)
{
	for (var arr = []; xs.b && ys.b && zs.b; xs = xs.b, ys = ys.b, zs = zs.b) // WHILE_CONSES
	{
		arr.push(A3(f, xs.a, ys.a, zs.a));
	}
	return _List_fromArray(arr);
});

var _List_map4 = F5(function(f, ws, xs, ys, zs)
{
	for (var arr = []; ws.b && xs.b && ys.b && zs.b; ws = ws.b, xs = xs.b, ys = ys.b, zs = zs.b) // WHILE_CONSES
	{
		arr.push(A4(f, ws.a, xs.a, ys.a, zs.a));
	}
	return _List_fromArray(arr);
});

var _List_map5 = F6(function(f, vs, ws, xs, ys, zs)
{
	for (var arr = []; vs.b && ws.b && xs.b && ys.b && zs.b; vs = vs.b, ws = ws.b, xs = xs.b, ys = ys.b, zs = zs.b) // WHILE_CONSES
	{
		arr.push(A5(f, vs.a, ws.a, xs.a, ys.a, zs.a));
	}
	return _List_fromArray(arr);
});

var _List_sortBy = F2(function(f, xs)
{
	return _List_fromArray(_List_toArray(xs).sort(function(a, b) {
		return _Utils_cmp(f(a), f(b));
	}));
});

var _List_sortWith = F2(function(f, xs)
{
	return _List_fromArray(_List_toArray(xs).sort(function(a, b) {
		var ord = A2(f, a, b);
		return ord === $elm$core$Basics$EQ ? 0 : ord === $elm$core$Basics$LT ? -1 : 1;
	}));
});



var _JsArray_empty = [];

function _JsArray_singleton(value)
{
    return [value];
}

function _JsArray_length(array)
{
    return array.length;
}

var _JsArray_initialize = F3(function(size, offset, func)
{
    var result = new Array(size);

    for (var i = 0; i < size; i++)
    {
        result[i] = func(offset + i);
    }

    return result;
});

var _JsArray_initializeFromList = F2(function (max, ls)
{
    var result = new Array(max);

    for (var i = 0; i < max && ls.b; i++)
    {
        result[i] = ls.a;
        ls = ls.b;
    }

    result.length = i;
    return _Utils_Tuple2(result, ls);
});

var _JsArray_unsafeGet = F2(function(index, array)
{
    return array[index];
});

var _JsArray_unsafeSet = F3(function(index, value, array)
{
    var length = array.length;
    var result = new Array(length);

    for (var i = 0; i < length; i++)
    {
        result[i] = array[i];
    }

    result[index] = value;
    return result;
});

var _JsArray_push = F2(function(value, array)
{
    var length = array.length;
    var result = new Array(length + 1);

    for (var i = 0; i < length; i++)
    {
        result[i] = array[i];
    }

    result[length] = value;
    return result;
});

var _JsArray_foldl = F3(function(func, acc, array)
{
    var length = array.length;

    for (var i = 0; i < length; i++)
    {
        acc = A2(func, array[i], acc);
    }

    return acc;
});

var _JsArray_foldr = F3(function(func, acc, array)
{
    for (var i = array.length - 1; i >= 0; i--)
    {
        acc = A2(func, array[i], acc);
    }

    return acc;
});

var _JsArray_map = F2(function(func, array)
{
    var length = array.length;
    var result = new Array(length);

    for (var i = 0; i < length; i++)
    {
        result[i] = func(array[i]);
    }

    return result;
});

var _JsArray_indexedMap = F3(function(func, offset, array)
{
    var length = array.length;
    var result = new Array(length);

    for (var i = 0; i < length; i++)
    {
        result[i] = A2(func, offset + i, array[i]);
    }

    return result;
});

var _JsArray_slice = F3(function(from, to, array)
{
    return array.slice(from, to);
});

var _JsArray_appendN = F3(function(n, dest, source)
{
    var destLen = dest.length;
    var itemsToCopy = n - destLen;

    if (itemsToCopy > source.length)
    {
        itemsToCopy = source.length;
    }

    var size = destLen + itemsToCopy;
    var result = new Array(size);

    for (var i = 0; i < destLen; i++)
    {
        result[i] = dest[i];
    }

    for (var i = 0; i < itemsToCopy; i++)
    {
        result[i + destLen] = source[i];
    }

    return result;
});



// LOG

var _Debug_log = F2(function(tag, value)
{
	return value;
});

var _Debug_log_UNUSED = F2(function(tag, value)
{
	console.log(tag + ': ' + _Debug_toString(value));
	return value;
});


// TODOS

function _Debug_todo(moduleName, region)
{
	return function(message) {
		_Debug_crash(8, moduleName, region, message);
	};
}

function _Debug_todoCase(moduleName, region, value)
{
	return function(message) {
		_Debug_crash(9, moduleName, region, value, message);
	};
}


// TO STRING

function _Debug_toString(value)
{
	return '<internals>';
}

function _Debug_toString_UNUSED(value)
{
	return _Debug_toAnsiString(false, value);
}

function _Debug_toAnsiString(ansi, value)
{
	if (typeof value === 'function')
	{
		return _Debug_internalColor(ansi, '<function>');
	}

	if (typeof value === 'boolean')
	{
		return _Debug_ctorColor(ansi, value ? 'True' : 'False');
	}

	if (typeof value === 'number')
	{
		return _Debug_numberColor(ansi, value + '');
	}

	if (value instanceof String)
	{
		return _Debug_charColor(ansi, "'" + _Debug_addSlashes(value, true) + "'");
	}

	if (typeof value === 'string')
	{
		return _Debug_stringColor(ansi, '"' + _Debug_addSlashes(value, false) + '"');
	}

	if (typeof value === 'object' && '$' in value)
	{
		var tag = value.$;

		if (typeof tag === 'number')
		{
			return _Debug_internalColor(ansi, '<internals>');
		}

		if (tag[0] === '#')
		{
			var output = [];
			for (var k in value)
			{
				if (k === '$') continue;
				output.push(_Debug_toAnsiString(ansi, value[k]));
			}
			return '(' + output.join(',') + ')';
		}

		if (tag === 'Set_elm_builtin')
		{
			return _Debug_ctorColor(ansi, 'Set')
				+ _Debug_fadeColor(ansi, '.fromList') + ' '
				+ _Debug_toAnsiString(ansi, $elm$core$Set$toList(value));
		}

		if (tag === 'RBNode_elm_builtin' || tag === 'RBEmpty_elm_builtin')
		{
			return _Debug_ctorColor(ansi, 'Dict')
				+ _Debug_fadeColor(ansi, '.fromList') + ' '
				+ _Debug_toAnsiString(ansi, $elm$core$Dict$toList(value));
		}

		if (tag === 'Array_elm_builtin')
		{
			return _Debug_ctorColor(ansi, 'Array')
				+ _Debug_fadeColor(ansi, '.fromList') + ' '
				+ _Debug_toAnsiString(ansi, $elm$core$Array$toList(value));
		}

		if (tag === '::' || tag === '[]')
		{
			var output = '[';

			value.b && (output += _Debug_toAnsiString(ansi, value.a), value = value.b)

			for (; value.b; value = value.b) // WHILE_CONS
			{
				output += ',' + _Debug_toAnsiString(ansi, value.a);
			}
			return output + ']';
		}

		var output = '';
		for (var i in value)
		{
			if (i === '$') continue;
			var str = _Debug_toAnsiString(ansi, value[i]);
			var c0 = str[0];
			var parenless = c0 === '{' || c0 === '(' || c0 === '[' || c0 === '<' || c0 === '"' || str.indexOf(' ') < 0;
			output += ' ' + (parenless ? str : '(' + str + ')');
		}
		return _Debug_ctorColor(ansi, tag) + output;
	}

	if (typeof DataView === 'function' && value instanceof DataView)
	{
		return _Debug_stringColor(ansi, '<' + value.byteLength + ' bytes>');
	}

	if (typeof File !== 'undefined' && value instanceof File)
	{
		return _Debug_internalColor(ansi, '<' + value.name + '>');
	}

	if (typeof value === 'object')
	{
		var output = [];
		for (var key in value)
		{
			var field = key[0] === '_' ? key.slice(1) : key;
			output.push(_Debug_fadeColor(ansi, field) + ' = ' + _Debug_toAnsiString(ansi, value[key]));
		}
		if (output.length === 0)
		{
			return '{}';
		}
		return '{ ' + output.join(', ') + ' }';
	}

	return _Debug_internalColor(ansi, '<internals>');
}

function _Debug_addSlashes(str, isChar)
{
	var s = str
		.replace(/\\/g, '\\\\')
		.replace(/\n/g, '\\n')
		.replace(/\t/g, '\\t')
		.replace(/\r/g, '\\r')
		.replace(/\v/g, '\\v')
		.replace(/\0/g, '\\0');

	if (isChar)
	{
		return s.replace(/\'/g, '\\\'');
	}
	else
	{
		return s.replace(/\"/g, '\\"');
	}
}

function _Debug_ctorColor(ansi, string)
{
	return ansi ? '\x1b[96m' + string + '\x1b[0m' : string;
}

function _Debug_numberColor(ansi, string)
{
	return ansi ? '\x1b[95m' + string + '\x1b[0m' : string;
}

function _Debug_stringColor(ansi, string)
{
	return ansi ? '\x1b[93m' + string + '\x1b[0m' : string;
}

function _Debug_charColor(ansi, string)
{
	return ansi ? '\x1b[92m' + string + '\x1b[0m' : string;
}

function _Debug_fadeColor(ansi, string)
{
	return ansi ? '\x1b[37m' + string + '\x1b[0m' : string;
}

function _Debug_internalColor(ansi, string)
{
	return ansi ? '\x1b[36m' + string + '\x1b[0m' : string;
}

function _Debug_toHexDigit(n)
{
	return String.fromCharCode(n < 10 ? 48 + n : 55 + n);
}


// CRASH


function _Debug_crash(identifier)
{
	throw new Error('https://github.com/elm/core/blob/1.0.0/hints/' + identifier + '.md');
}


function _Debug_crash_UNUSED(identifier, fact1, fact2, fact3, fact4)
{
	switch(identifier)
	{
		case 0:
			throw new Error('What node should I take over? In JavaScript I need something like:\n\n    Elm.Main.init({\n        node: document.getElementById("elm-node")\n    })\n\nYou need to do this with any Browser.sandbox or Browser.element program.');

		case 1:
			throw new Error('Browser.application programs cannot handle URLs like this:\n\n    ' + document.location.href + '\n\nWhat is the root? The root of your file system? Try looking at this program with `elm reactor` or some other server.');

		case 2:
			var jsonErrorString = fact1;
			throw new Error('Problem with the flags given to your Elm program on initialization.\n\n' + jsonErrorString);

		case 3:
			var portName = fact1;
			throw new Error('There can only be one port named `' + portName + '`, but your program has multiple.');

		case 4:
			var portName = fact1;
			var problem = fact2;
			throw new Error('Trying to send an unexpected type of value through port `' + portName + '`:\n' + problem);

		case 5:
			throw new Error('Trying to use `(==)` on functions.\nThere is no way to know if functions are "the same" in the Elm sense.\nRead more about this at https://package.elm-lang.org/packages/elm/core/latest/Basics#== which describes why it is this way and what the better version will look like.');

		case 6:
			var moduleName = fact1;
			throw new Error('Your page is loading multiple Elm scripts with a module named ' + moduleName + '. Maybe a duplicate script is getting loaded accidentally? If not, rename one of them so I know which is which!');

		case 8:
			var moduleName = fact1;
			var region = fact2;
			var message = fact3;
			throw new Error('TODO in module `' + moduleName + '` ' + _Debug_regionToString(region) + '\n\n' + message);

		case 9:
			var moduleName = fact1;
			var region = fact2;
			var value = fact3;
			var message = fact4;
			throw new Error(
				'TODO in module `' + moduleName + '` from the `case` expression '
				+ _Debug_regionToString(region) + '\n\nIt received the following value:\n\n    '
				+ _Debug_toString(value).replace('\n', '\n    ')
				+ '\n\nBut the branch that handles it says:\n\n    ' + message.replace('\n', '\n    ')
			);

		case 10:
			throw new Error('Bug in https://github.com/elm/virtual-dom/issues');

		case 11:
			throw new Error('Cannot perform mod 0. Division by zero error.');
	}
}

function _Debug_regionToString(region)
{
	if (region.aR.ae === region.a8.ae)
	{
		return 'on line ' + region.aR.ae;
	}
	return 'on lines ' + region.aR.ae + ' through ' + region.a8.ae;
}



// MATH

var _Basics_add = F2(function(a, b) { return a + b; });
var _Basics_sub = F2(function(a, b) { return a - b; });
var _Basics_mul = F2(function(a, b) { return a * b; });
var _Basics_fdiv = F2(function(a, b) { return a / b; });
var _Basics_idiv = F2(function(a, b) { return (a / b) | 0; });
var _Basics_pow = F2(Math.pow);

var _Basics_remainderBy = F2(function(b, a) { return a % b; });

// https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/divmodnote-letter.pdf
var _Basics_modBy = F2(function(modulus, x)
{
	var answer = x % modulus;
	return modulus === 0
		? _Debug_crash(11)
		:
	((answer > 0 && modulus < 0) || (answer < 0 && modulus > 0))
		? answer + modulus
		: answer;
});


// TRIGONOMETRY

var _Basics_pi = Math.PI;
var _Basics_e = Math.E;
var _Basics_cos = Math.cos;
var _Basics_sin = Math.sin;
var _Basics_tan = Math.tan;
var _Basics_acos = Math.acos;
var _Basics_asin = Math.asin;
var _Basics_atan = Math.atan;
var _Basics_atan2 = F2(Math.atan2);


// MORE MATH

function _Basics_toFloat(x) { return x; }
function _Basics_truncate(n) { return n | 0; }
function _Basics_isInfinite(n) { return n === Infinity || n === -Infinity; }

var _Basics_ceiling = Math.ceil;
var _Basics_floor = Math.floor;
var _Basics_round = Math.round;
var _Basics_sqrt = Math.sqrt;
var _Basics_log = Math.log;
var _Basics_isNaN = isNaN;


// BOOLEANS

function _Basics_not(bool) { return !bool; }
var _Basics_and = F2(function(a, b) { return a && b; });
var _Basics_or  = F2(function(a, b) { return a || b; });
var _Basics_xor = F2(function(a, b) { return a !== b; });



var _String_cons = F2(function(chr, str)
{
	return chr + str;
});

function _String_uncons(string)
{
	var word = string.charCodeAt(0);
	return !isNaN(word)
		? $elm$core$Maybe$Just(
			0xD800 <= word && word <= 0xDBFF
				? _Utils_Tuple2(_Utils_chr(string[0] + string[1]), string.slice(2))
				: _Utils_Tuple2(_Utils_chr(string[0]), string.slice(1))
		)
		: $elm$core$Maybe$Nothing;
}

var _String_append = F2(function(a, b)
{
	return a + b;
});

function _String_length(str)
{
	return str.length;
}

var _String_map = F2(function(func, string)
{
	var len = string.length;
	var array = new Array(len);
	var i = 0;
	while (i < len)
	{
		var word = string.charCodeAt(i);
		if (0xD800 <= word && word <= 0xDBFF)
		{
			array[i] = func(_Utils_chr(string[i] + string[i+1]));
			i += 2;
			continue;
		}
		array[i] = func(_Utils_chr(string[i]));
		i++;
	}
	return array.join('');
});

var _String_filter = F2(function(isGood, str)
{
	var arr = [];
	var len = str.length;
	var i = 0;
	while (i < len)
	{
		var char = str[i];
		var word = str.charCodeAt(i);
		i++;
		if (0xD800 <= word && word <= 0xDBFF)
		{
			char += str[i];
			i++;
		}

		if (isGood(_Utils_chr(char)))
		{
			arr.push(char);
		}
	}
	return arr.join('');
});

function _String_reverse(str)
{
	var len = str.length;
	var arr = new Array(len);
	var i = 0;
	while (i < len)
	{
		var word = str.charCodeAt(i);
		if (0xD800 <= word && word <= 0xDBFF)
		{
			arr[len - i] = str[i + 1];
			i++;
			arr[len - i] = str[i - 1];
			i++;
		}
		else
		{
			arr[len - i] = str[i];
			i++;
		}
	}
	return arr.join('');
}

var _String_foldl = F3(function(func, state, string)
{
	var len = string.length;
	var i = 0;
	while (i < len)
	{
		var char = string[i];
		var word = string.charCodeAt(i);
		i++;
		if (0xD800 <= word && word <= 0xDBFF)
		{
			char += string[i];
			i++;
		}
		state = A2(func, _Utils_chr(char), state);
	}
	return state;
});

var _String_foldr = F3(function(func, state, string)
{
	var i = string.length;
	while (i--)
	{
		var char = string[i];
		var word = string.charCodeAt(i);
		if (0xDC00 <= word && word <= 0xDFFF)
		{
			i--;
			char = string[i] + char;
		}
		state = A2(func, _Utils_chr(char), state);
	}
	return state;
});

var _String_split = F2(function(sep, str)
{
	return str.split(sep);
});

var _String_join = F2(function(sep, strs)
{
	return strs.join(sep);
});

var _String_slice = F3(function(start, end, str) {
	return str.slice(start, end);
});

function _String_trim(str)
{
	return str.trim();
}

function _String_trimLeft(str)
{
	return str.replace(/^\s+/, '');
}

function _String_trimRight(str)
{
	return str.replace(/\s+$/, '');
}

function _String_words(str)
{
	return _List_fromArray(str.trim().split(/\s+/g));
}

function _String_lines(str)
{
	return _List_fromArray(str.split(/\r\n|\r|\n/g));
}

function _String_toUpper(str)
{
	return str.toUpperCase();
}

function _String_toLower(str)
{
	return str.toLowerCase();
}

var _String_any = F2(function(isGood, string)
{
	var i = string.length;
	while (i--)
	{
		var char = string[i];
		var word = string.charCodeAt(i);
		if (0xDC00 <= word && word <= 0xDFFF)
		{
			i--;
			char = string[i] + char;
		}
		if (isGood(_Utils_chr(char)))
		{
			return true;
		}
	}
	return false;
});

var _String_all = F2(function(isGood, string)
{
	var i = string.length;
	while (i--)
	{
		var char = string[i];
		var word = string.charCodeAt(i);
		if (0xDC00 <= word && word <= 0xDFFF)
		{
			i--;
			char = string[i] + char;
		}
		if (!isGood(_Utils_chr(char)))
		{
			return false;
		}
	}
	return true;
});

var _String_contains = F2(function(sub, str)
{
	return str.indexOf(sub) > -1;
});

var _String_startsWith = F2(function(sub, str)
{
	return str.indexOf(sub) === 0;
});

var _String_endsWith = F2(function(sub, str)
{
	return str.length >= sub.length &&
		str.lastIndexOf(sub) === str.length - sub.length;
});

var _String_indexes = F2(function(sub, str)
{
	var subLen = sub.length;

	if (subLen < 1)
	{
		return _List_Nil;
	}

	var i = 0;
	var is = [];

	while ((i = str.indexOf(sub, i)) > -1)
	{
		is.push(i);
		i = i + subLen;
	}

	return _List_fromArray(is);
});


// TO STRING

function _String_fromNumber(number)
{
	return number + '';
}


// INT CONVERSIONS

function _String_toInt(str)
{
	var total = 0;
	var code0 = str.charCodeAt(0);
	var start = code0 == 0x2B /* + */ || code0 == 0x2D /* - */ ? 1 : 0;

	for (var i = start; i < str.length; ++i)
	{
		var code = str.charCodeAt(i);
		if (code < 0x30 || 0x39 < code)
		{
			return $elm$core$Maybe$Nothing;
		}
		total = 10 * total + code - 0x30;
	}

	return i == start
		? $elm$core$Maybe$Nothing
		: $elm$core$Maybe$Just(code0 == 0x2D ? -total : total);
}


// FLOAT CONVERSIONS

function _String_toFloat(s)
{
	// check if it is a hex, octal, or binary number
	if (s.length === 0 || /[\sxbo]/.test(s))
	{
		return $elm$core$Maybe$Nothing;
	}
	var n = +s;
	// faster isNaN check
	return n === n ? $elm$core$Maybe$Just(n) : $elm$core$Maybe$Nothing;
}

function _String_fromList(chars)
{
	return _List_toArray(chars).join('');
}




function _Char_toCode(char)
{
	var code = char.charCodeAt(0);
	if (0xD800 <= code && code <= 0xDBFF)
	{
		return (code - 0xD800) * 0x400 + char.charCodeAt(1) - 0xDC00 + 0x10000
	}
	return code;
}

function _Char_fromCode(code)
{
	return _Utils_chr(
		(code < 0 || 0x10FFFF < code)
			? '\uFFFD'
			:
		(code <= 0xFFFF)
			? String.fromCharCode(code)
			:
		(code -= 0x10000,
			String.fromCharCode(Math.floor(code / 0x400) + 0xD800, code % 0x400 + 0xDC00)
		)
	);
}

function _Char_toUpper(char)
{
	return _Utils_chr(char.toUpperCase());
}

function _Char_toLower(char)
{
	return _Utils_chr(char.toLowerCase());
}

function _Char_toLocaleUpper(char)
{
	return _Utils_chr(char.toLocaleUpperCase());
}

function _Char_toLocaleLower(char)
{
	return _Utils_chr(char.toLocaleLowerCase());
}



/**_UNUSED/
function _Json_errorToString(error)
{
	return $elm$json$Json$Decode$errorToString(error);
}
//*/


// CORE DECODERS

function _Json_succeed(msg)
{
	return {
		$: 0,
		a: msg
	};
}

function _Json_fail(msg)
{
	return {
		$: 1,
		a: msg
	};
}

function _Json_decodePrim(decoder)
{
	return { $: 2, b: decoder };
}

var _Json_decodeInt = _Json_decodePrim(function(value) {
	return (typeof value !== 'number')
		? _Json_expecting('an INT', value)
		:
	(-2147483647 < value && value < 2147483647 && (value | 0) === value)
		? $elm$core$Result$Ok(value)
		:
	(isFinite(value) && !(value % 1))
		? $elm$core$Result$Ok(value)
		: _Json_expecting('an INT', value);
});

var _Json_decodeBool = _Json_decodePrim(function(value) {
	return (typeof value === 'boolean')
		? $elm$core$Result$Ok(value)
		: _Json_expecting('a BOOL', value);
});

var _Json_decodeFloat = _Json_decodePrim(function(value) {
	return (typeof value === 'number')
		? $elm$core$Result$Ok(value)
		: _Json_expecting('a FLOAT', value);
});

var _Json_decodeValue = _Json_decodePrim(function(value) {
	return $elm$core$Result$Ok(_Json_wrap(value));
});

var _Json_decodeString = _Json_decodePrim(function(value) {
	return (typeof value === 'string')
		? $elm$core$Result$Ok(value)
		: (value instanceof String)
			? $elm$core$Result$Ok(value + '')
			: _Json_expecting('a STRING', value);
});

function _Json_decodeList(decoder) { return { $: 3, b: decoder }; }
function _Json_decodeArray(decoder) { return { $: 4, b: decoder }; }

function _Json_decodeNull(value) { return { $: 5, c: value }; }

var _Json_decodeField = F2(function(field, decoder)
{
	return {
		$: 6,
		d: field,
		b: decoder
	};
});

var _Json_decodeIndex = F2(function(index, decoder)
{
	return {
		$: 7,
		e: index,
		b: decoder
	};
});

function _Json_decodeKeyValuePairs(decoder)
{
	return {
		$: 8,
		b: decoder
	};
}

function _Json_mapMany(f, decoders)
{
	return {
		$: 9,
		f: f,
		g: decoders
	};
}

var _Json_andThen = F2(function(callback, decoder)
{
	return {
		$: 10,
		b: decoder,
		h: callback
	};
});

function _Json_oneOf(decoders)
{
	return {
		$: 11,
		g: decoders
	};
}


// DECODING OBJECTS

var _Json_map1 = F2(function(f, d1)
{
	return _Json_mapMany(f, [d1]);
});

var _Json_map2 = F3(function(f, d1, d2)
{
	return _Json_mapMany(f, [d1, d2]);
});

var _Json_map3 = F4(function(f, d1, d2, d3)
{
	return _Json_mapMany(f, [d1, d2, d3]);
});

var _Json_map4 = F5(function(f, d1, d2, d3, d4)
{
	return _Json_mapMany(f, [d1, d2, d3, d4]);
});

var _Json_map5 = F6(function(f, d1, d2, d3, d4, d5)
{
	return _Json_mapMany(f, [d1, d2, d3, d4, d5]);
});

var _Json_map6 = F7(function(f, d1, d2, d3, d4, d5, d6)
{
	return _Json_mapMany(f, [d1, d2, d3, d4, d5, d6]);
});

var _Json_map7 = F8(function(f, d1, d2, d3, d4, d5, d6, d7)
{
	return _Json_mapMany(f, [d1, d2, d3, d4, d5, d6, d7]);
});

var _Json_map8 = F9(function(f, d1, d2, d3, d4, d5, d6, d7, d8)
{
	return _Json_mapMany(f, [d1, d2, d3, d4, d5, d6, d7, d8]);
});


// DECODE

var _Json_runOnString = F2(function(decoder, string)
{
	try
	{
		var value = JSON.parse(string);
		return _Json_runHelp(decoder, value);
	}
	catch (e)
	{
		return $elm$core$Result$Err(A2($elm$json$Json$Decode$Failure, 'This is not valid JSON! ' + e.message, _Json_wrap(string)));
	}
});

var _Json_run = F2(function(decoder, value)
{
	return _Json_runHelp(decoder, _Json_unwrap(value));
});

function _Json_runHelp(decoder, value)
{
	switch (decoder.$)
	{
		case 2:
			return decoder.b(value);

		case 5:
			return (value === null)
				? $elm$core$Result$Ok(decoder.c)
				: _Json_expecting('null', value);

		case 3:
			if (!_Json_isArray(value))
			{
				return _Json_expecting('a LIST', value);
			}
			return _Json_runArrayDecoder(decoder.b, value, _List_fromArray);

		case 4:
			if (!_Json_isArray(value))
			{
				return _Json_expecting('an ARRAY', value);
			}
			return _Json_runArrayDecoder(decoder.b, value, _Json_toElmArray);

		case 6:
			var field = decoder.d;
			if (typeof value !== 'object' || value === null || !(field in value))
			{
				return _Json_expecting('an OBJECT with a field named `' + field + '`', value);
			}
			var result = _Json_runHelp(decoder.b, value[field]);
			return ($elm$core$Result$isOk(result)) ? result : $elm$core$Result$Err(A2($elm$json$Json$Decode$Field, field, result.a));

		case 7:
			var index = decoder.e;
			if (!_Json_isArray(value))
			{
				return _Json_expecting('an ARRAY', value);
			}
			if (index >= value.length)
			{
				return _Json_expecting('a LONGER array. Need index ' + index + ' but only see ' + value.length + ' entries', value);
			}
			var result = _Json_runHelp(decoder.b, value[index]);
			return ($elm$core$Result$isOk(result)) ? result : $elm$core$Result$Err(A2($elm$json$Json$Decode$Index, index, result.a));

		case 8:
			if (typeof value !== 'object' || value === null || _Json_isArray(value))
			{
				return _Json_expecting('an OBJECT', value);
			}

			var keyValuePairs = _List_Nil;
			// TODO test perf of Object.keys and switch when support is good enough
			for (var key in value)
			{
				if (value.hasOwnProperty(key))
				{
					var result = _Json_runHelp(decoder.b, value[key]);
					if (!$elm$core$Result$isOk(result))
					{
						return $elm$core$Result$Err(A2($elm$json$Json$Decode$Field, key, result.a));
					}
					keyValuePairs = _List_Cons(_Utils_Tuple2(key, result.a), keyValuePairs);
				}
			}
			return $elm$core$Result$Ok($elm$core$List$reverse(keyValuePairs));

		case 9:
			var answer = decoder.f;
			var decoders = decoder.g;
			for (var i = 0; i < decoders.length; i++)
			{
				var result = _Json_runHelp(decoders[i], value);
				if (!$elm$core$Result$isOk(result))
				{
					return result;
				}
				answer = answer(result.a);
			}
			return $elm$core$Result$Ok(answer);

		case 10:
			var result = _Json_runHelp(decoder.b, value);
			return (!$elm$core$Result$isOk(result))
				? result
				: _Json_runHelp(decoder.h(result.a), value);

		case 11:
			var errors = _List_Nil;
			for (var temp = decoder.g; temp.b; temp = temp.b) // WHILE_CONS
			{
				var result = _Json_runHelp(temp.a, value);
				if ($elm$core$Result$isOk(result))
				{
					return result;
				}
				errors = _List_Cons(result.a, errors);
			}
			return $elm$core$Result$Err($elm$json$Json$Decode$OneOf($elm$core$List$reverse(errors)));

		case 1:
			return $elm$core$Result$Err(A2($elm$json$Json$Decode$Failure, decoder.a, _Json_wrap(value)));

		case 0:
			return $elm$core$Result$Ok(decoder.a);
	}
}

function _Json_runArrayDecoder(decoder, value, toElmValue)
{
	var len = value.length;
	var array = new Array(len);
	for (var i = 0; i < len; i++)
	{
		var result = _Json_runHelp(decoder, value[i]);
		if (!$elm$core$Result$isOk(result))
		{
			return $elm$core$Result$Err(A2($elm$json$Json$Decode$Index, i, result.a));
		}
		array[i] = result.a;
	}
	return $elm$core$Result$Ok(toElmValue(array));
}

function _Json_isArray(value)
{
	return Array.isArray(value) || (typeof FileList !== 'undefined' && value instanceof FileList);
}

function _Json_toElmArray(array)
{
	return A2($elm$core$Array$initialize, array.length, function(i) { return array[i]; });
}

function _Json_expecting(type, value)
{
	return $elm$core$Result$Err(A2($elm$json$Json$Decode$Failure, 'Expecting ' + type, _Json_wrap(value)));
}


// EQUALITY

function _Json_equality(x, y)
{
	if (x === y)
	{
		return true;
	}

	if (x.$ !== y.$)
	{
		return false;
	}

	switch (x.$)
	{
		case 0:
		case 1:
			return x.a === y.a;

		case 2:
			return x.b === y.b;

		case 5:
			return x.c === y.c;

		case 3:
		case 4:
		case 8:
			return _Json_equality(x.b, y.b);

		case 6:
			return x.d === y.d && _Json_equality(x.b, y.b);

		case 7:
			return x.e === y.e && _Json_equality(x.b, y.b);

		case 9:
			return x.f === y.f && _Json_listEquality(x.g, y.g);

		case 10:
			return x.h === y.h && _Json_equality(x.b, y.b);

		case 11:
			return _Json_listEquality(x.g, y.g);
	}
}

function _Json_listEquality(aDecoders, bDecoders)
{
	var len = aDecoders.length;
	if (len !== bDecoders.length)
	{
		return false;
	}
	for (var i = 0; i < len; i++)
	{
		if (!_Json_equality(aDecoders[i], bDecoders[i]))
		{
			return false;
		}
	}
	return true;
}


// ENCODE

var _Json_encode = F2(function(indentLevel, value)
{
	return JSON.stringify(_Json_unwrap(value), null, indentLevel) + '';
});

function _Json_wrap_UNUSED(value) { return { $: 0, a: value }; }
function _Json_unwrap_UNUSED(value) { return value.a; }

function _Json_wrap(value) { return value; }
function _Json_unwrap(value) { return value; }

function _Json_emptyArray() { return []; }
function _Json_emptyObject() { return {}; }

var _Json_addField = F3(function(key, value, object)
{
	object[key] = _Json_unwrap(value);
	return object;
});

function _Json_addEntry(func)
{
	return F2(function(entry, array)
	{
		array.push(_Json_unwrap(func(entry)));
		return array;
	});
}

var _Json_encodeNull = _Json_wrap(null);



// TASKS

function _Scheduler_succeed(value)
{
	return {
		$: 0,
		a: value
	};
}

function _Scheduler_fail(error)
{
	return {
		$: 1,
		a: error
	};
}

function _Scheduler_binding(callback)
{
	return {
		$: 2,
		b: callback,
		c: null
	};
}

var _Scheduler_andThen = F2(function(callback, task)
{
	return {
		$: 3,
		b: callback,
		d: task
	};
});

var _Scheduler_onError = F2(function(callback, task)
{
	return {
		$: 4,
		b: callback,
		d: task
	};
});

function _Scheduler_receive(callback)
{
	return {
		$: 5,
		b: callback
	};
}


// PROCESSES

var _Scheduler_guid = 0;

function _Scheduler_rawSpawn(task)
{
	var proc = {
		$: 0,
		e: _Scheduler_guid++,
		f: task,
		g: null,
		h: []
	};

	_Scheduler_enqueue(proc);

	return proc;
}

function _Scheduler_spawn(task)
{
	return _Scheduler_binding(function(callback) {
		callback(_Scheduler_succeed(_Scheduler_rawSpawn(task)));
	});
}

function _Scheduler_rawSend(proc, msg)
{
	proc.h.push(msg);
	_Scheduler_enqueue(proc);
}

var _Scheduler_send = F2(function(proc, msg)
{
	return _Scheduler_binding(function(callback) {
		_Scheduler_rawSend(proc, msg);
		callback(_Scheduler_succeed(_Utils_Tuple0));
	});
});

function _Scheduler_kill(proc)
{
	return _Scheduler_binding(function(callback) {
		var task = proc.f;
		if (task.$ === 2 && task.c)
		{
			task.c();
		}

		proc.f = null;

		callback(_Scheduler_succeed(_Utils_Tuple0));
	});
}


/* STEP PROCESSES

type alias Process =
  { $ : tag
  , id : unique_id
  , root : Task
  , stack : null | { $: SUCCEED | FAIL, a: callback, b: stack }
  , mailbox : [msg]
  }

*/


var _Scheduler_working = false;
var _Scheduler_queue = [];


function _Scheduler_enqueue(proc)
{
	_Scheduler_queue.push(proc);
	if (_Scheduler_working)
	{
		return;
	}
	_Scheduler_working = true;
	while (proc = _Scheduler_queue.shift())
	{
		_Scheduler_step(proc);
	}
	_Scheduler_working = false;
}


function _Scheduler_step(proc)
{
	while (proc.f)
	{
		var rootTag = proc.f.$;
		if (rootTag === 0 || rootTag === 1)
		{
			while (proc.g && proc.g.$ !== rootTag)
			{
				proc.g = proc.g.i;
			}
			if (!proc.g)
			{
				return;
			}
			proc.f = proc.g.b(proc.f.a);
			proc.g = proc.g.i;
		}
		else if (rootTag === 2)
		{
			proc.f.c = proc.f.b(function(newRoot) {
				proc.f = newRoot;
				_Scheduler_enqueue(proc);
			});
			return;
		}
		else if (rootTag === 5)
		{
			if (proc.h.length === 0)
			{
				return;
			}
			proc.f = proc.f.b(proc.h.shift());
		}
		else // if (rootTag === 3 || rootTag === 4)
		{
			proc.g = {
				$: rootTag === 3 ? 0 : 1,
				b: proc.f.b,
				i: proc.g
			};
			proc.f = proc.f.d;
		}
	}
}



function _Process_sleep(time)
{
	return _Scheduler_binding(function(callback) {
		var id = setTimeout(function() {
			callback(_Scheduler_succeed(_Utils_Tuple0));
		}, time);

		return function() { clearTimeout(id); };
	});
}




// PROGRAMS


var _Platform_worker = F4(function(impl, flagDecoder, debugMetadata, args)
{
	return _Platform_initialize(
		flagDecoder,
		args,
		impl.dD,
		impl.fs,
		impl.eZ,
		function() { return function() {} }
	);
});



// INITIALIZE A PROGRAM


function _Platform_initialize(flagDecoder, args, init, update, subscriptions, stepperBuilder)
{
	var result = A2(_Json_run, flagDecoder, _Json_wrap(args ? args['flags'] : undefined));
	$elm$core$Result$isOk(result) || _Debug_crash(2 /**_UNUSED/, _Json_errorToString(result.a) /**/);
	var managers = {};
	var initPair = init(result.a);
	var model = initPair.a;
	var stepper = stepperBuilder(sendToApp, model);
	var ports = _Platform_setupEffects(managers, sendToApp);

	function sendToApp(msg, viewMetadata)
	{
		var pair = A2(update, msg, model);
		stepper(model = pair.a, viewMetadata);
		_Platform_enqueueEffects(managers, pair.b, subscriptions(model));
	}

	_Platform_enqueueEffects(managers, initPair.b, subscriptions(model));

	return ports ? { ports: ports } : {};
}



// TRACK PRELOADS
//
// This is used by code in elm/browser and elm/http
// to register any HTTP requests that are triggered by init.
//


var _Platform_preload;


function _Platform_registerPreload(url)
{
	_Platform_preload.add(url);
}



// EFFECT MANAGERS


var _Platform_effectManagers = {};


function _Platform_setupEffects(managers, sendToApp)
{
	var ports;

	// setup all necessary effect managers
	for (var key in _Platform_effectManagers)
	{
		var manager = _Platform_effectManagers[key];

		if (manager.a)
		{
			ports = ports || {};
			ports[key] = manager.a(key, sendToApp);
		}

		managers[key] = _Platform_instantiateManager(manager, sendToApp);
	}

	return ports;
}


function _Platform_createManager(init, onEffects, onSelfMsg, cmdMap, subMap)
{
	return {
		b: init,
		c: onEffects,
		d: onSelfMsg,
		e: cmdMap,
		f: subMap
	};
}


function _Platform_instantiateManager(info, sendToApp)
{
	var router = {
		g: sendToApp,
		h: undefined
	};

	var onEffects = info.c;
	var onSelfMsg = info.d;
	var cmdMap = info.e;
	var subMap = info.f;

	function loop(state)
	{
		return A2(_Scheduler_andThen, loop, _Scheduler_receive(function(msg)
		{
			var value = msg.a;

			if (msg.$ === 0)
			{
				return A3(onSelfMsg, router, value, state);
			}

			return cmdMap && subMap
				? A4(onEffects, router, value.i, value.j, state)
				: A3(onEffects, router, cmdMap ? value.i : value.j, state);
		}));
	}

	return router.h = _Scheduler_rawSpawn(A2(_Scheduler_andThen, loop, info.b));
}



// ROUTING


var _Platform_sendToApp = F2(function(router, msg)
{
	return _Scheduler_binding(function(callback)
	{
		router.g(msg);
		callback(_Scheduler_succeed(_Utils_Tuple0));
	});
});


var _Platform_sendToSelf = F2(function(router, msg)
{
	return A2(_Scheduler_send, router.h, {
		$: 0,
		a: msg
	});
});



// BAGS


function _Platform_leaf(home)
{
	return function(value)
	{
		return {
			$: 1,
			k: home,
			l: value
		};
	};
}


function _Platform_batch(list)
{
	return {
		$: 2,
		m: list
	};
}


var _Platform_map = F2(function(tagger, bag)
{
	return {
		$: 3,
		n: tagger,
		o: bag
	}
});



// PIPE BAGS INTO EFFECT MANAGERS
//
// Effects must be queued!
//
// Say your init contains a synchronous command, like Time.now or Time.here
//
//   - This will produce a batch of effects (FX_1)
//   - The synchronous task triggers the subsequent `update` call
//   - This will produce a batch of effects (FX_2)
//
// If we just start dispatching FX_2, subscriptions from FX_2 can be processed
// before subscriptions from FX_1. No good! Earlier versions of this code had
// this problem, leading to these reports:
//
//   https://github.com/elm/core/issues/980
//   https://github.com/elm/core/pull/981
//   https://github.com/elm/compiler/issues/1776
//
// The queue is necessary to avoid ordering issues for synchronous commands.


// Why use true/false here? Why not just check the length of the queue?
// The goal is to detect "are we currently dispatching effects?" If we
// are, we need to bail and let the ongoing while loop handle things.
//
// Now say the queue has 1 element. When we dequeue the final element,
// the queue will be empty, but we are still actively dispatching effects.
// So you could get queue jumping in a really tricky category of cases.
//
var _Platform_effectsQueue = [];
var _Platform_effectsActive = false;


function _Platform_enqueueEffects(managers, cmdBag, subBag)
{
	_Platform_effectsQueue.push({ p: managers, q: cmdBag, r: subBag });

	if (_Platform_effectsActive) return;

	_Platform_effectsActive = true;
	for (var fx; fx = _Platform_effectsQueue.shift(); )
	{
		_Platform_dispatchEffects(fx.p, fx.q, fx.r);
	}
	_Platform_effectsActive = false;
}


function _Platform_dispatchEffects(managers, cmdBag, subBag)
{
	var effectsDict = {};
	_Platform_gatherEffects(true, cmdBag, effectsDict, null);
	_Platform_gatherEffects(false, subBag, effectsDict, null);

	for (var home in managers)
	{
		_Scheduler_rawSend(managers[home], {
			$: 'fx',
			a: effectsDict[home] || { i: _List_Nil, j: _List_Nil }
		});
	}
}


function _Platform_gatherEffects(isCmd, bag, effectsDict, taggers)
{
	switch (bag.$)
	{
		case 1:
			var home = bag.k;
			var effect = _Platform_toEffect(isCmd, home, taggers, bag.l);
			effectsDict[home] = _Platform_insert(isCmd, effect, effectsDict[home]);
			return;

		case 2:
			for (var list = bag.m; list.b; list = list.b) // WHILE_CONS
			{
				_Platform_gatherEffects(isCmd, list.a, effectsDict, taggers);
			}
			return;

		case 3:
			_Platform_gatherEffects(isCmd, bag.o, effectsDict, {
				s: bag.n,
				t: taggers
			});
			return;
	}
}


function _Platform_toEffect(isCmd, home, taggers, value)
{
	function applyTaggers(x)
	{
		for (var temp = taggers; temp; temp = temp.t)
		{
			x = temp.s(x);
		}
		return x;
	}

	var map = isCmd
		? _Platform_effectManagers[home].e
		: _Platform_effectManagers[home].f;

	return A2(map, applyTaggers, value)
}


function _Platform_insert(isCmd, newEffect, effects)
{
	effects = effects || { i: _List_Nil, j: _List_Nil };

	isCmd
		? (effects.i = _List_Cons(newEffect, effects.i))
		: (effects.j = _List_Cons(newEffect, effects.j));

	return effects;
}



// PORTS


function _Platform_checkPortName(name)
{
	if (_Platform_effectManagers[name])
	{
		_Debug_crash(3, name)
	}
}



// OUTGOING PORTS


function _Platform_outgoingPort(name, converter)
{
	_Platform_checkPortName(name);
	_Platform_effectManagers[name] = {
		e: _Platform_outgoingPortMap,
		u: converter,
		a: _Platform_setupOutgoingPort
	};
	return _Platform_leaf(name);
}


var _Platform_outgoingPortMap = F2(function(tagger, value) { return value; });


function _Platform_setupOutgoingPort(name)
{
	var subs = [];
	var converter = _Platform_effectManagers[name].u;

	// CREATE MANAGER

	var init = _Process_sleep(0);

	_Platform_effectManagers[name].b = init;
	_Platform_effectManagers[name].c = F3(function(router, cmdList, state)
	{
		for ( ; cmdList.b; cmdList = cmdList.b) // WHILE_CONS
		{
			// grab a separate reference to subs in case unsubscribe is called
			var currentSubs = subs;
			var value = _Json_unwrap(converter(cmdList.a));
			for (var i = 0; i < currentSubs.length; i++)
			{
				currentSubs[i](value);
			}
		}
		return init;
	});

	// PUBLIC API

	function subscribe(callback)
	{
		subs.push(callback);
	}

	function unsubscribe(callback)
	{
		// copy subs into a new array in case unsubscribe is called within a
		// subscribed callback
		subs = subs.slice();
		var index = subs.indexOf(callback);
		if (index >= 0)
		{
			subs.splice(index, 1);
		}
	}

	return {
		subscribe: subscribe,
		unsubscribe: unsubscribe
	};
}



// INCOMING PORTS


function _Platform_incomingPort(name, converter)
{
	_Platform_checkPortName(name);
	_Platform_effectManagers[name] = {
		f: _Platform_incomingPortMap,
		u: converter,
		a: _Platform_setupIncomingPort
	};
	return _Platform_leaf(name);
}


var _Platform_incomingPortMap = F2(function(tagger, finalTagger)
{
	return function(value)
	{
		return tagger(finalTagger(value));
	};
});


function _Platform_setupIncomingPort(name, sendToApp)
{
	var subs = _List_Nil;
	var converter = _Platform_effectManagers[name].u;

	// CREATE MANAGER

	var init = _Scheduler_succeed(null);

	_Platform_effectManagers[name].b = init;
	_Platform_effectManagers[name].c = F3(function(router, subList, state)
	{
		subs = subList;
		return init;
	});

	// PUBLIC API

	function send(incomingValue)
	{
		var result = A2(_Json_run, converter, _Json_wrap(incomingValue));

		$elm$core$Result$isOk(result) || _Debug_crash(4, name, result.a);

		var value = result.a;
		for (var temp = subs; temp.b; temp = temp.b) // WHILE_CONS
		{
			sendToApp(temp.a(value));
		}
	}

	return { send: send };
}



// EXPORT ELM MODULES
//
// Have DEBUG and PROD versions so that we can (1) give nicer errors in
// debug mode and (2) not pay for the bits needed for that in prod mode.
//


function _Platform_export(exports)
{
	scope['Elm']
		? _Platform_mergeExportsProd(scope['Elm'], exports)
		: scope['Elm'] = exports;
}


function _Platform_mergeExportsProd(obj, exports)
{
	for (var name in exports)
	{
		(name in obj)
			? (name == 'init')
				? _Debug_crash(6)
				: _Platform_mergeExportsProd(obj[name], exports[name])
			: (obj[name] = exports[name]);
	}
}


function _Platform_export_UNUSED(exports)
{
	scope['Elm']
		? _Platform_mergeExportsDebug('Elm', scope['Elm'], exports)
		: scope['Elm'] = exports;
}


function _Platform_mergeExportsDebug(moduleName, obj, exports)
{
	for (var name in exports)
	{
		(name in obj)
			? (name == 'init')
				? _Debug_crash(6, moduleName)
				: _Platform_mergeExportsDebug(moduleName + '.' + name, obj[name], exports[name])
			: (obj[name] = exports[name]);
	}
}




// HELPERS


var _VirtualDom_divertHrefToApp;

var _VirtualDom_doc = typeof document !== 'undefined' ? document : {};


function _VirtualDom_appendChild(parent, child)
{
	parent.appendChild(child);
}

var _VirtualDom_init = F4(function(virtualNode, flagDecoder, debugMetadata, args)
{
	// NOTE: this function needs _Platform_export available to work

	/**/
	var node = args['node'];
	//*/
	/**_UNUSED/
	var node = args && args['node'] ? args['node'] : _Debug_crash(0);
	//*/

	node.parentNode.replaceChild(
		_VirtualDom_render(virtualNode, function() {}),
		node
	);

	return {};
});



// TEXT


function _VirtualDom_text(string)
{
	return {
		$: 0,
		a: string
	};
}



// NODE


var _VirtualDom_nodeNS = F2(function(namespace, tag)
{
	return F2(function(factList, kidList)
	{
		for (var kids = [], descendantsCount = 0; kidList.b; kidList = kidList.b) // WHILE_CONS
		{
			var kid = kidList.a;
			descendantsCount += (kid.b || 0);
			kids.push(kid);
		}
		descendantsCount += kids.length;

		return {
			$: 1,
			c: tag,
			d: _VirtualDom_organizeFacts(factList),
			e: kids,
			f: namespace,
			b: descendantsCount
		};
	});
});


var _VirtualDom_node = _VirtualDom_nodeNS(undefined);



// KEYED NODE


var _VirtualDom_keyedNodeNS = F2(function(namespace, tag)
{
	return F2(function(factList, kidList)
	{
		for (var kids = [], descendantsCount = 0; kidList.b; kidList = kidList.b) // WHILE_CONS
		{
			var kid = kidList.a;
			descendantsCount += (kid.b.b || 0);
			kids.push(kid);
		}
		descendantsCount += kids.length;

		return {
			$: 2,
			c: tag,
			d: _VirtualDom_organizeFacts(factList),
			e: kids,
			f: namespace,
			b: descendantsCount
		};
	});
});


var _VirtualDom_keyedNode = _VirtualDom_keyedNodeNS(undefined);



// CUSTOM


function _VirtualDom_custom(factList, model, render, diff)
{
	return {
		$: 3,
		d: _VirtualDom_organizeFacts(factList),
		g: model,
		h: render,
		i: diff
	};
}



// MAP


var _VirtualDom_map = F2(function(tagger, node)
{
	return {
		$: 4,
		j: tagger,
		k: node,
		b: 1 + (node.b || 0)
	};
});



// LAZY


function _VirtualDom_thunk(refs, thunk)
{
	return {
		$: 5,
		l: refs,
		m: thunk,
		k: undefined
	};
}

var _VirtualDom_lazy = F2(function(func, a)
{
	return _VirtualDom_thunk([func, a], function() {
		return func(a);
	});
});

var _VirtualDom_lazy2 = F3(function(func, a, b)
{
	return _VirtualDom_thunk([func, a, b], function() {
		return A2(func, a, b);
	});
});

var _VirtualDom_lazy3 = F4(function(func, a, b, c)
{
	return _VirtualDom_thunk([func, a, b, c], function() {
		return A3(func, a, b, c);
	});
});

var _VirtualDom_lazy4 = F5(function(func, a, b, c, d)
{
	return _VirtualDom_thunk([func, a, b, c, d], function() {
		return A4(func, a, b, c, d);
	});
});

var _VirtualDom_lazy5 = F6(function(func, a, b, c, d, e)
{
	return _VirtualDom_thunk([func, a, b, c, d, e], function() {
		return A5(func, a, b, c, d, e);
	});
});

var _VirtualDom_lazy6 = F7(function(func, a, b, c, d, e, f)
{
	return _VirtualDom_thunk([func, a, b, c, d, e, f], function() {
		return A6(func, a, b, c, d, e, f);
	});
});

var _VirtualDom_lazy7 = F8(function(func, a, b, c, d, e, f, g)
{
	return _VirtualDom_thunk([func, a, b, c, d, e, f, g], function() {
		return A7(func, a, b, c, d, e, f, g);
	});
});

var _VirtualDom_lazy8 = F9(function(func, a, b, c, d, e, f, g, h)
{
	return _VirtualDom_thunk([func, a, b, c, d, e, f, g, h], function() {
		return A8(func, a, b, c, d, e, f, g, h);
	});
});



// FACTS


var _VirtualDom_on = F2(function(key, handler)
{
	return {
		$: 'a0',
		n: key,
		o: handler
	};
});
var _VirtualDom_style = F2(function(key, value)
{
	return {
		$: 'a1',
		n: key,
		o: value
	};
});
var _VirtualDom_property = F2(function(key, value)
{
	return {
		$: 'a2',
		n: key,
		o: value
	};
});
var _VirtualDom_attribute = F2(function(key, value)
{
	return {
		$: 'a3',
		n: key,
		o: value
	};
});
var _VirtualDom_attributeNS = F3(function(namespace, key, value)
{
	return {
		$: 'a4',
		n: key,
		o: { f: namespace, o: value }
	};
});



// XSS ATTACK VECTOR CHECKS
//
// For some reason, tabs can appear in href protocols and it still works.
// So '\tjava\tSCRIPT:alert("!!!")' and 'javascript:alert("!!!")' are the same
// in practice. That is why _VirtualDom_RE_js and _VirtualDom_RE_js_html look
// so freaky.
//
// Pulling the regular expressions out to the top level gives a slight speed
// boost in small benchmarks (4-10%) but hoisting values to reduce allocation
// can be unpredictable in large programs where JIT may have a harder time with
// functions are not fully self-contained. The benefit is more that the js and
// js_html ones are so weird that I prefer to see them near each other.


var _VirtualDom_RE_script = /^script$/i;
var _VirtualDom_RE_on_formAction = /^(on|formAction$)/i;
var _VirtualDom_RE_js = /^\s*j\s*a\s*v\s*a\s*s\s*c\s*r\s*i\s*p\s*t\s*:/i;
var _VirtualDom_RE_js_html = /^\s*(j\s*a\s*v\s*a\s*s\s*c\s*r\s*i\s*p\s*t\s*:|d\s*a\s*t\s*a\s*:\s*t\s*e\s*x\s*t\s*\/\s*h\s*t\s*m\s*l\s*(,|;))/i;


function _VirtualDom_noScript(tag)
{
	return _VirtualDom_RE_script.test(tag) ? 'p' : tag;
}

function _VirtualDom_noOnOrFormAction(key)
{
	return _VirtualDom_RE_on_formAction.test(key) ? 'data-' + key : key;
}

function _VirtualDom_noInnerHtmlOrFormAction(key)
{
	return key == 'innerHTML' || key == 'formAction' ? 'data-' + key : key;
}

function _VirtualDom_noJavaScriptUri(value)
{
	return _VirtualDom_RE_js.test(value)
		? /**/''//*//**_UNUSED/'javascript:alert("This is an XSS vector. Please use ports or web components instead.")'//*/
		: value;
}

function _VirtualDom_noJavaScriptOrHtmlUri(value)
{
	return _VirtualDom_RE_js_html.test(value)
		? /**/''//*//**_UNUSED/'javascript:alert("This is an XSS vector. Please use ports or web components instead.")'//*/
		: value;
}

function _VirtualDom_noJavaScriptOrHtmlJson(value)
{
	return (typeof _Json_unwrap(value) === 'string' && _VirtualDom_RE_js_html.test(_Json_unwrap(value)))
		? _Json_wrap(
			/**/''//*//**_UNUSED/'javascript:alert("This is an XSS vector. Please use ports or web components instead.")'//*/
		) : value;
}



// MAP FACTS


var _VirtualDom_mapAttribute = F2(function(func, attr)
{
	return (attr.$ === 'a0')
		? A2(_VirtualDom_on, attr.n, _VirtualDom_mapHandler(func, attr.o))
		: attr;
});

function _VirtualDom_mapHandler(func, handler)
{
	var tag = $elm$virtual_dom$VirtualDom$toHandlerInt(handler);

	// 0 = Normal
	// 1 = MayStopPropagation
	// 2 = MayPreventDefault
	// 3 = Custom

	return {
		$: handler.$,
		a:
			!tag
				? A2($elm$json$Json$Decode$map, func, handler.a)
				:
			A3($elm$json$Json$Decode$map2,
				tag < 3
					? _VirtualDom_mapEventTuple
					: _VirtualDom_mapEventRecord,
				$elm$json$Json$Decode$succeed(func),
				handler.a
			)
	};
}

var _VirtualDom_mapEventTuple = F2(function(func, tuple)
{
	return _Utils_Tuple2(func(tuple.a), tuple.b);
});

var _VirtualDom_mapEventRecord = F2(function(func, record)
{
	return {
		G: func(record.G),
		aS: record.aS,
		aL: record.aL
	}
});



// ORGANIZE FACTS


function _VirtualDom_organizeFacts(factList)
{
	for (var facts = {}; factList.b; factList = factList.b) // WHILE_CONS
	{
		var entry = factList.a;

		var tag = entry.$;
		var key = entry.n;
		var value = entry.o;

		if (tag === 'a2')
		{
			(key === 'className')
				? _VirtualDom_addClass(facts, key, _Json_unwrap(value))
				: facts[key] = _Json_unwrap(value);

			continue;
		}

		var subFacts = facts[tag] || (facts[tag] = {});
		(tag === 'a3' && key === 'class')
			? _VirtualDom_addClass(subFacts, key, value)
			: subFacts[key] = value;
	}

	return facts;
}

function _VirtualDom_addClass(object, key, newClass)
{
	var classes = object[key];
	object[key] = classes ? classes + ' ' + newClass : newClass;
}



// RENDER


function _VirtualDom_render(vNode, eventNode)
{
	var tag = vNode.$;

	if (tag === 5)
	{
		return _VirtualDom_render(vNode.k || (vNode.k = vNode.m()), eventNode);
	}

	if (tag === 0)
	{
		return _VirtualDom_doc.createTextNode(vNode.a);
	}

	if (tag === 4)
	{
		var subNode = vNode.k;
		var tagger = vNode.j;

		while (subNode.$ === 4)
		{
			typeof tagger !== 'object'
				? tagger = [tagger, subNode.j]
				: tagger.push(subNode.j);

			subNode = subNode.k;
		}

		var subEventRoot = { j: tagger, p: eventNode };
		var domNode = _VirtualDom_render(subNode, subEventRoot);
		domNode.elm_event_node_ref = subEventRoot;
		return domNode;
	}

	if (tag === 3)
	{
		var domNode = vNode.h(vNode.g);
		_VirtualDom_applyFacts(domNode, eventNode, vNode.d);
		return domNode;
	}

	// at this point `tag` must be 1 or 2

	var domNode = vNode.f
		? _VirtualDom_doc.createElementNS(vNode.f, vNode.c)
		: _VirtualDom_doc.createElement(vNode.c);

	if (_VirtualDom_divertHrefToApp && vNode.c == 'a')
	{
		domNode.addEventListener('click', _VirtualDom_divertHrefToApp(domNode));
	}

	_VirtualDom_applyFacts(domNode, eventNode, vNode.d);

	for (var kids = vNode.e, i = 0; i < kids.length; i++)
	{
		_VirtualDom_appendChild(domNode, _VirtualDom_render(tag === 1 ? kids[i] : kids[i].b, eventNode));
	}

	return domNode;
}



// APPLY FACTS


function _VirtualDom_applyFacts(domNode, eventNode, facts)
{
	for (var key in facts)
	{
		var value = facts[key];

		key === 'a1'
			? _VirtualDom_applyStyles(domNode, value)
			:
		key === 'a0'
			? _VirtualDom_applyEvents(domNode, eventNode, value)
			:
		key === 'a3'
			? _VirtualDom_applyAttrs(domNode, value)
			:
		key === 'a4'
			? _VirtualDom_applyAttrsNS(domNode, value)
			:
		((key !== 'value' && key !== 'checked') || domNode[key] !== value) && (domNode[key] = value);
	}
}



// APPLY STYLES


function _VirtualDom_applyStyles(domNode, styles)
{
	var domNodeStyle = domNode.style;

	for (var key in styles)
	{
		domNodeStyle[key] = styles[key];
	}
}



// APPLY ATTRS


function _VirtualDom_applyAttrs(domNode, attrs)
{
	for (var key in attrs)
	{
		var value = attrs[key];
		typeof value !== 'undefined'
			? domNode.setAttribute(key, value)
			: domNode.removeAttribute(key);
	}
}



// APPLY NAMESPACED ATTRS


function _VirtualDom_applyAttrsNS(domNode, nsAttrs)
{
	for (var key in nsAttrs)
	{
		var pair = nsAttrs[key];
		var namespace = pair.f;
		var value = pair.o;

		typeof value !== 'undefined'
			? domNode.setAttributeNS(namespace, key, value)
			: domNode.removeAttributeNS(namespace, key);
	}
}



// APPLY EVENTS


function _VirtualDom_applyEvents(domNode, eventNode, events)
{
	var allCallbacks = domNode.elmFs || (domNode.elmFs = {});

	for (var key in events)
	{
		var newHandler = events[key];
		var oldCallback = allCallbacks[key];

		if (!newHandler)
		{
			domNode.removeEventListener(key, oldCallback);
			allCallbacks[key] = undefined;
			continue;
		}

		if (oldCallback)
		{
			var oldHandler = oldCallback.q;
			if (oldHandler.$ === newHandler.$)
			{
				oldCallback.q = newHandler;
				continue;
			}
			domNode.removeEventListener(key, oldCallback);
		}

		oldCallback = _VirtualDom_makeCallback(eventNode, newHandler);
		domNode.addEventListener(key, oldCallback,
			_VirtualDom_passiveSupported
			&& { passive: $elm$virtual_dom$VirtualDom$toHandlerInt(newHandler) < 2 }
		);
		allCallbacks[key] = oldCallback;
	}
}



// PASSIVE EVENTS


var _VirtualDom_passiveSupported;

try
{
	window.addEventListener('t', null, Object.defineProperty({}, 'passive', {
		get: function() { _VirtualDom_passiveSupported = true; }
	}));
}
catch(e) {}



// EVENT HANDLERS


function _VirtualDom_makeCallback(eventNode, initialHandler)
{
	function callback(event)
	{
		var handler = callback.q;
		var result = _Json_runHelp(handler.a, event);

		if (!$elm$core$Result$isOk(result))
		{
			return;
		}

		var tag = $elm$virtual_dom$VirtualDom$toHandlerInt(handler);

		// 0 = Normal
		// 1 = MayStopPropagation
		// 2 = MayPreventDefault
		// 3 = Custom

		var value = result.a;
		var message = !tag ? value : tag < 3 ? value.a : value.G;
		var stopPropagation = tag == 1 ? value.b : tag == 3 && value.aS;
		var currentEventNode = (
			stopPropagation && event.stopPropagation(),
			(tag == 2 ? value.b : tag == 3 && value.aL) && event.preventDefault(),
			eventNode
		);
		var tagger;
		var i;
		while (tagger = currentEventNode.j)
		{
			if (typeof tagger == 'function')
			{
				message = tagger(message);
			}
			else
			{
				for (var i = tagger.length; i--; )
				{
					message = tagger[i](message);
				}
			}
			currentEventNode = currentEventNode.p;
		}
		currentEventNode(message, stopPropagation); // stopPropagation implies isSync
	}

	callback.q = initialHandler;

	return callback;
}

function _VirtualDom_equalEvents(x, y)
{
	return x.$ == y.$ && _Json_equality(x.a, y.a);
}



// DIFF


// TODO: Should we do patches like in iOS?
//
// type Patch
//   = At Int Patch
//   | Batch (List Patch)
//   | Change ...
//
// How could it not be better?
//
function _VirtualDom_diff(x, y)
{
	var patches = [];
	_VirtualDom_diffHelp(x, y, patches, 0);
	return patches;
}


function _VirtualDom_pushPatch(patches, type, index, data)
{
	var patch = {
		$: type,
		r: index,
		s: data,
		t: undefined,
		u: undefined
	};
	patches.push(patch);
	return patch;
}


function _VirtualDom_diffHelp(x, y, patches, index)
{
	if (x === y)
	{
		return;
	}

	var xType = x.$;
	var yType = y.$;

	// Bail if you run into different types of nodes. Implies that the
	// structure has changed significantly and it's not worth a diff.
	if (xType !== yType)
	{
		if (xType === 1 && yType === 2)
		{
			y = _VirtualDom_dekey(y);
			yType = 1;
		}
		else
		{
			_VirtualDom_pushPatch(patches, 0, index, y);
			return;
		}
	}

	// Now we know that both nodes are the same $.
	switch (yType)
	{
		case 5:
			var xRefs = x.l;
			var yRefs = y.l;
			var i = xRefs.length;
			var same = i === yRefs.length;
			while (same && i--)
			{
				same = xRefs[i] === yRefs[i];
			}
			if (same)
			{
				y.k = x.k;
				return;
			}
			y.k = y.m();
			var subPatches = [];
			_VirtualDom_diffHelp(x.k, y.k, subPatches, 0);
			subPatches.length > 0 && _VirtualDom_pushPatch(patches, 1, index, subPatches);
			return;

		case 4:
			// gather nested taggers
			var xTaggers = x.j;
			var yTaggers = y.j;
			var nesting = false;

			var xSubNode = x.k;
			while (xSubNode.$ === 4)
			{
				nesting = true;

				typeof xTaggers !== 'object'
					? xTaggers = [xTaggers, xSubNode.j]
					: xTaggers.push(xSubNode.j);

				xSubNode = xSubNode.k;
			}

			var ySubNode = y.k;
			while (ySubNode.$ === 4)
			{
				nesting = true;

				typeof yTaggers !== 'object'
					? yTaggers = [yTaggers, ySubNode.j]
					: yTaggers.push(ySubNode.j);

				ySubNode = ySubNode.k;
			}

			// Just bail if different numbers of taggers. This implies the
			// structure of the virtual DOM has changed.
			if (nesting && xTaggers.length !== yTaggers.length)
			{
				_VirtualDom_pushPatch(patches, 0, index, y);
				return;
			}

			// check if taggers are "the same"
			if (nesting ? !_VirtualDom_pairwiseRefEqual(xTaggers, yTaggers) : xTaggers !== yTaggers)
			{
				_VirtualDom_pushPatch(patches, 2, index, yTaggers);
			}

			// diff everything below the taggers
			_VirtualDom_diffHelp(xSubNode, ySubNode, patches, index + 1);
			return;

		case 0:
			if (x.a !== y.a)
			{
				_VirtualDom_pushPatch(patches, 3, index, y.a);
			}
			return;

		case 1:
			_VirtualDom_diffNodes(x, y, patches, index, _VirtualDom_diffKids);
			return;

		case 2:
			_VirtualDom_diffNodes(x, y, patches, index, _VirtualDom_diffKeyedKids);
			return;

		case 3:
			if (x.h !== y.h)
			{
				_VirtualDom_pushPatch(patches, 0, index, y);
				return;
			}

			var factsDiff = _VirtualDom_diffFacts(x.d, y.d);
			factsDiff && _VirtualDom_pushPatch(patches, 4, index, factsDiff);

			var patch = y.i(x.g, y.g);
			patch && _VirtualDom_pushPatch(patches, 5, index, patch);

			return;
	}
}

// assumes the incoming arrays are the same length
function _VirtualDom_pairwiseRefEqual(as, bs)
{
	for (var i = 0; i < as.length; i++)
	{
		if (as[i] !== bs[i])
		{
			return false;
		}
	}

	return true;
}

function _VirtualDom_diffNodes(x, y, patches, index, diffKids)
{
	// Bail if obvious indicators have changed. Implies more serious
	// structural changes such that it's not worth it to diff.
	if (x.c !== y.c || x.f !== y.f)
	{
		_VirtualDom_pushPatch(patches, 0, index, y);
		return;
	}

	var factsDiff = _VirtualDom_diffFacts(x.d, y.d);
	factsDiff && _VirtualDom_pushPatch(patches, 4, index, factsDiff);

	diffKids(x, y, patches, index);
}



// DIFF FACTS


// TODO Instead of creating a new diff object, it's possible to just test if
// there *is* a diff. During the actual patch, do the diff again and make the
// modifications directly. This way, there's no new allocations. Worth it?
function _VirtualDom_diffFacts(x, y, category)
{
	var diff;

	// look for changes and removals
	for (var xKey in x)
	{
		if (xKey === 'a1' || xKey === 'a0' || xKey === 'a3' || xKey === 'a4')
		{
			var subDiff = _VirtualDom_diffFacts(x[xKey], y[xKey] || {}, xKey);
			if (subDiff)
			{
				diff = diff || {};
				diff[xKey] = subDiff;
			}
			continue;
		}

		// remove if not in the new facts
		if (!(xKey in y))
		{
			diff = diff || {};
			diff[xKey] =
				!category
					? (typeof x[xKey] === 'string' ? '' : null)
					:
				(category === 'a1')
					? ''
					:
				(category === 'a0' || category === 'a3')
					? undefined
					:
				{ f: x[xKey].f, o: undefined };

			continue;
		}

		var xValue = x[xKey];
		var yValue = y[xKey];

		// reference equal, so don't worry about it
		if (xValue === yValue && xKey !== 'value' && xKey !== 'checked'
			|| category === 'a0' && _VirtualDom_equalEvents(xValue, yValue))
		{
			continue;
		}

		diff = diff || {};
		diff[xKey] = yValue;
	}

	// add new stuff
	for (var yKey in y)
	{
		if (!(yKey in x))
		{
			diff = diff || {};
			diff[yKey] = y[yKey];
		}
	}

	return diff;
}



// DIFF KIDS


function _VirtualDom_diffKids(xParent, yParent, patches, index)
{
	var xKids = xParent.e;
	var yKids = yParent.e;

	var xLen = xKids.length;
	var yLen = yKids.length;

	// FIGURE OUT IF THERE ARE INSERTS OR REMOVALS

	if (xLen > yLen)
	{
		_VirtualDom_pushPatch(patches, 6, index, {
			v: yLen,
			i: xLen - yLen
		});
	}
	else if (xLen < yLen)
	{
		_VirtualDom_pushPatch(patches, 7, index, {
			v: xLen,
			e: yKids
		});
	}

	// PAIRWISE DIFF EVERYTHING ELSE

	for (var minLen = xLen < yLen ? xLen : yLen, i = 0; i < minLen; i++)
	{
		var xKid = xKids[i];
		_VirtualDom_diffHelp(xKid, yKids[i], patches, ++index);
		index += xKid.b || 0;
	}
}



// KEYED DIFF


function _VirtualDom_diffKeyedKids(xParent, yParent, patches, rootIndex)
{
	var localPatches = [];

	var changes = {}; // Dict String Entry
	var inserts = []; // Array { index : Int, entry : Entry }
	// type Entry = { tag : String, vnode : VNode, index : Int, data : _ }

	var xKids = xParent.e;
	var yKids = yParent.e;
	var xLen = xKids.length;
	var yLen = yKids.length;
	var xIndex = 0;
	var yIndex = 0;

	var index = rootIndex;

	while (xIndex < xLen && yIndex < yLen)
	{
		var x = xKids[xIndex];
		var y = yKids[yIndex];

		var xKey = x.a;
		var yKey = y.a;
		var xNode = x.b;
		var yNode = y.b;

		var newMatch = undefined;
		var oldMatch = undefined;

		// check if keys match

		if (xKey === yKey)
		{
			index++;
			_VirtualDom_diffHelp(xNode, yNode, localPatches, index);
			index += xNode.b || 0;

			xIndex++;
			yIndex++;
			continue;
		}

		// look ahead 1 to detect insertions and removals.

		var xNext = xKids[xIndex + 1];
		var yNext = yKids[yIndex + 1];

		if (xNext)
		{
			var xNextKey = xNext.a;
			var xNextNode = xNext.b;
			oldMatch = yKey === xNextKey;
		}

		if (yNext)
		{
			var yNextKey = yNext.a;
			var yNextNode = yNext.b;
			newMatch = xKey === yNextKey;
		}


		// swap x and y
		if (newMatch && oldMatch)
		{
			index++;
			_VirtualDom_diffHelp(xNode, yNextNode, localPatches, index);
			_VirtualDom_insertNode(changes, localPatches, xKey, yNode, yIndex, inserts);
			index += xNode.b || 0;

			index++;
			_VirtualDom_removeNode(changes, localPatches, xKey, xNextNode, index);
			index += xNextNode.b || 0;

			xIndex += 2;
			yIndex += 2;
			continue;
		}

		// insert y
		if (newMatch)
		{
			index++;
			_VirtualDom_insertNode(changes, localPatches, yKey, yNode, yIndex, inserts);
			_VirtualDom_diffHelp(xNode, yNextNode, localPatches, index);
			index += xNode.b || 0;

			xIndex += 1;
			yIndex += 2;
			continue;
		}

		// remove x
		if (oldMatch)
		{
			index++;
			_VirtualDom_removeNode(changes, localPatches, xKey, xNode, index);
			index += xNode.b || 0;

			index++;
			_VirtualDom_diffHelp(xNextNode, yNode, localPatches, index);
			index += xNextNode.b || 0;

			xIndex += 2;
			yIndex += 1;
			continue;
		}

		// remove x, insert y
		if (xNext && xNextKey === yNextKey)
		{
			index++;
			_VirtualDom_removeNode(changes, localPatches, xKey, xNode, index);
			_VirtualDom_insertNode(changes, localPatches, yKey, yNode, yIndex, inserts);
			index += xNode.b || 0;

			index++;
			_VirtualDom_diffHelp(xNextNode, yNextNode, localPatches, index);
			index += xNextNode.b || 0;

			xIndex += 2;
			yIndex += 2;
			continue;
		}

		break;
	}

	// eat up any remaining nodes with removeNode and insertNode

	while (xIndex < xLen)
	{
		index++;
		var x = xKids[xIndex];
		var xNode = x.b;
		_VirtualDom_removeNode(changes, localPatches, x.a, xNode, index);
		index += xNode.b || 0;
		xIndex++;
	}

	while (yIndex < yLen)
	{
		var endInserts = endInserts || [];
		var y = yKids[yIndex];
		_VirtualDom_insertNode(changes, localPatches, y.a, y.b, undefined, endInserts);
		yIndex++;
	}

	if (localPatches.length > 0 || inserts.length > 0 || endInserts)
	{
		_VirtualDom_pushPatch(patches, 8, rootIndex, {
			w: localPatches,
			x: inserts,
			y: endInserts
		});
	}
}



// CHANGES FROM KEYED DIFF


var _VirtualDom_POSTFIX = '_elmW6BL';


function _VirtualDom_insertNode(changes, localPatches, key, vnode, yIndex, inserts)
{
	var entry = changes[key];

	// never seen this key before
	if (!entry)
	{
		entry = {
			c: 0,
			z: vnode,
			r: yIndex,
			s: undefined
		};

		inserts.push({ r: yIndex, A: entry });
		changes[key] = entry;

		return;
	}

	// this key was removed earlier, a match!
	if (entry.c === 1)
	{
		inserts.push({ r: yIndex, A: entry });

		entry.c = 2;
		var subPatches = [];
		_VirtualDom_diffHelp(entry.z, vnode, subPatches, entry.r);
		entry.r = yIndex;
		entry.s.s = {
			w: subPatches,
			A: entry
		};

		return;
	}

	// this key has already been inserted or moved, a duplicate!
	_VirtualDom_insertNode(changes, localPatches, key + _VirtualDom_POSTFIX, vnode, yIndex, inserts);
}


function _VirtualDom_removeNode(changes, localPatches, key, vnode, index)
{
	var entry = changes[key];

	// never seen this key before
	if (!entry)
	{
		var patch = _VirtualDom_pushPatch(localPatches, 9, index, undefined);

		changes[key] = {
			c: 1,
			z: vnode,
			r: index,
			s: patch
		};

		return;
	}

	// this key was inserted earlier, a match!
	if (entry.c === 0)
	{
		entry.c = 2;
		var subPatches = [];
		_VirtualDom_diffHelp(vnode, entry.z, subPatches, index);

		_VirtualDom_pushPatch(localPatches, 9, index, {
			w: subPatches,
			A: entry
		});

		return;
	}

	// this key has already been removed or moved, a duplicate!
	_VirtualDom_removeNode(changes, localPatches, key + _VirtualDom_POSTFIX, vnode, index);
}



// ADD DOM NODES
//
// Each DOM node has an "index" assigned in order of traversal. It is important
// to minimize our crawl over the actual DOM, so these indexes (along with the
// descendantsCount of virtual nodes) let us skip touching entire subtrees of
// the DOM if we know there are no patches there.


function _VirtualDom_addDomNodes(domNode, vNode, patches, eventNode)
{
	_VirtualDom_addDomNodesHelp(domNode, vNode, patches, 0, 0, vNode.b, eventNode);
}


// assumes `patches` is non-empty and indexes increase monotonically.
function _VirtualDom_addDomNodesHelp(domNode, vNode, patches, i, low, high, eventNode)
{
	var patch = patches[i];
	var index = patch.r;

	while (index === low)
	{
		var patchType = patch.$;

		if (patchType === 1)
		{
			_VirtualDom_addDomNodes(domNode, vNode.k, patch.s, eventNode);
		}
		else if (patchType === 8)
		{
			patch.t = domNode;
			patch.u = eventNode;

			var subPatches = patch.s.w;
			if (subPatches.length > 0)
			{
				_VirtualDom_addDomNodesHelp(domNode, vNode, subPatches, 0, low, high, eventNode);
			}
		}
		else if (patchType === 9)
		{
			patch.t = domNode;
			patch.u = eventNode;

			var data = patch.s;
			if (data)
			{
				data.A.s = domNode;
				var subPatches = data.w;
				if (subPatches.length > 0)
				{
					_VirtualDom_addDomNodesHelp(domNode, vNode, subPatches, 0, low, high, eventNode);
				}
			}
		}
		else
		{
			patch.t = domNode;
			patch.u = eventNode;
		}

		i++;

		if (!(patch = patches[i]) || (index = patch.r) > high)
		{
			return i;
		}
	}

	var tag = vNode.$;

	if (tag === 4)
	{
		var subNode = vNode.k;

		while (subNode.$ === 4)
		{
			subNode = subNode.k;
		}

		return _VirtualDom_addDomNodesHelp(domNode, subNode, patches, i, low + 1, high, domNode.elm_event_node_ref);
	}

	// tag must be 1 or 2 at this point

	var vKids = vNode.e;
	var childNodes = domNode.childNodes;
	for (var j = 0; j < vKids.length; j++)
	{
		low++;
		var vKid = tag === 1 ? vKids[j] : vKids[j].b;
		var nextLow = low + (vKid.b || 0);
		if (low <= index && index <= nextLow)
		{
			i = _VirtualDom_addDomNodesHelp(childNodes[j], vKid, patches, i, low, nextLow, eventNode);
			if (!(patch = patches[i]) || (index = patch.r) > high)
			{
				return i;
			}
		}
		low = nextLow;
	}
	return i;
}



// APPLY PATCHES


function _VirtualDom_applyPatches(rootDomNode, oldVirtualNode, patches, eventNode)
{
	if (patches.length === 0)
	{
		return rootDomNode;
	}

	_VirtualDom_addDomNodes(rootDomNode, oldVirtualNode, patches, eventNode);
	return _VirtualDom_applyPatchesHelp(rootDomNode, patches);
}

function _VirtualDom_applyPatchesHelp(rootDomNode, patches)
{
	for (var i = 0; i < patches.length; i++)
	{
		var patch = patches[i];
		var localDomNode = patch.t
		var newNode = _VirtualDom_applyPatch(localDomNode, patch);
		if (localDomNode === rootDomNode)
		{
			rootDomNode = newNode;
		}
	}
	return rootDomNode;
}

function _VirtualDom_applyPatch(domNode, patch)
{
	switch (patch.$)
	{
		case 0:
			return _VirtualDom_applyPatchRedraw(domNode, patch.s, patch.u);

		case 4:
			_VirtualDom_applyFacts(domNode, patch.u, patch.s);
			return domNode;

		case 3:
			domNode.replaceData(0, domNode.length, patch.s);
			return domNode;

		case 1:
			return _VirtualDom_applyPatchesHelp(domNode, patch.s);

		case 2:
			if (domNode.elm_event_node_ref)
			{
				domNode.elm_event_node_ref.j = patch.s;
			}
			else
			{
				domNode.elm_event_node_ref = { j: patch.s, p: patch.u };
			}
			return domNode;

		case 6:
			var data = patch.s;
			for (var i = 0; i < data.i; i++)
			{
				domNode.removeChild(domNode.childNodes[data.v]);
			}
			return domNode;

		case 7:
			var data = patch.s;
			var kids = data.e;
			var i = data.v;
			var theEnd = domNode.childNodes[i];
			for (; i < kids.length; i++)
			{
				domNode.insertBefore(_VirtualDom_render(kids[i], patch.u), theEnd);
			}
			return domNode;

		case 9:
			var data = patch.s;
			if (!data)
			{
				domNode.parentNode.removeChild(domNode);
				return domNode;
			}
			var entry = data.A;
			if (typeof entry.r !== 'undefined')
			{
				domNode.parentNode.removeChild(domNode);
			}
			entry.s = _VirtualDom_applyPatchesHelp(domNode, data.w);
			return domNode;

		case 8:
			return _VirtualDom_applyPatchReorder(domNode, patch);

		case 5:
			return patch.s(domNode);

		default:
			_Debug_crash(10); // 'Ran into an unknown patch!'
	}
}


function _VirtualDom_applyPatchRedraw(domNode, vNode, eventNode)
{
	var parentNode = domNode.parentNode;
	var newNode = _VirtualDom_render(vNode, eventNode);

	if (!newNode.elm_event_node_ref)
	{
		newNode.elm_event_node_ref = domNode.elm_event_node_ref;
	}

	if (parentNode && newNode !== domNode)
	{
		parentNode.replaceChild(newNode, domNode);
	}
	return newNode;
}


function _VirtualDom_applyPatchReorder(domNode, patch)
{
	var data = patch.s;

	// remove end inserts
	var frag = _VirtualDom_applyPatchReorderEndInsertsHelp(data.y, patch);

	// removals
	domNode = _VirtualDom_applyPatchesHelp(domNode, data.w);

	// inserts
	var inserts = data.x;
	for (var i = 0; i < inserts.length; i++)
	{
		var insert = inserts[i];
		var entry = insert.A;
		var node = entry.c === 2
			? entry.s
			: _VirtualDom_render(entry.z, patch.u);
		domNode.insertBefore(node, domNode.childNodes[insert.r]);
	}

	// add end inserts
	if (frag)
	{
		_VirtualDom_appendChild(domNode, frag);
	}

	return domNode;
}


function _VirtualDom_applyPatchReorderEndInsertsHelp(endInserts, patch)
{
	if (!endInserts)
	{
		return;
	}

	var frag = _VirtualDom_doc.createDocumentFragment();
	for (var i = 0; i < endInserts.length; i++)
	{
		var insert = endInserts[i];
		var entry = insert.A;
		_VirtualDom_appendChild(frag, entry.c === 2
			? entry.s
			: _VirtualDom_render(entry.z, patch.u)
		);
	}
	return frag;
}


function _VirtualDom_virtualize(node)
{
	// TEXT NODES

	if (node.nodeType === 3)
	{
		return _VirtualDom_text(node.textContent);
	}


	// WEIRD NODES

	if (node.nodeType !== 1)
	{
		return _VirtualDom_text('');
	}


	// ELEMENT NODES

	var attrList = _List_Nil;
	var attrs = node.attributes;
	for (var i = attrs.length; i--; )
	{
		var attr = attrs[i];
		var name = attr.name;
		var value = attr.value;
		attrList = _List_Cons( A2(_VirtualDom_attribute, name, value), attrList );
	}

	var tag = node.tagName.toLowerCase();
	var kidList = _List_Nil;
	var kids = node.childNodes;

	for (var i = kids.length; i--; )
	{
		kidList = _List_Cons(_VirtualDom_virtualize(kids[i]), kidList);
	}
	return A3(_VirtualDom_node, tag, attrList, kidList);
}

function _VirtualDom_dekey(keyedNode)
{
	var keyedKids = keyedNode.e;
	var len = keyedKids.length;
	var kids = new Array(len);
	for (var i = 0; i < len; i++)
	{
		kids[i] = keyedKids[i].b;
	}

	return {
		$: 1,
		c: keyedNode.c,
		d: keyedNode.d,
		e: kids,
		f: keyedNode.f,
		b: keyedNode.b
	};
}




// ELEMENT


var _Debugger_element;

var _Browser_element = _Debugger_element || F4(function(impl, flagDecoder, debugMetadata, args)
{
	return _Platform_initialize(
		flagDecoder,
		args,
		impl.dD,
		impl.fs,
		impl.eZ,
		function(sendToApp, initialModel) {
			var view = impl.fC;
			/**/
			var domNode = args['node'];
			//*/
			/**_UNUSED/
			var domNode = args && args['node'] ? args['node'] : _Debug_crash(0);
			//*/
			var currNode = _VirtualDom_virtualize(domNode);

			return _Browser_makeAnimator(initialModel, function(model)
			{
				var nextNode = view(model);
				var patches = _VirtualDom_diff(currNode, nextNode);
				domNode = _VirtualDom_applyPatches(domNode, currNode, patches, sendToApp);
				currNode = nextNode;
			});
		}
	);
});



// DOCUMENT


var _Debugger_document;

var _Browser_document = _Debugger_document || F4(function(impl, flagDecoder, debugMetadata, args)
{
	return _Platform_initialize(
		flagDecoder,
		args,
		impl.dD,
		impl.fs,
		impl.eZ,
		function(sendToApp, initialModel) {
			var divertHrefToApp = impl.aQ && impl.aQ(sendToApp)
			var view = impl.fC;
			var title = _VirtualDom_doc.title;
			var bodyNode = _VirtualDom_doc.body;
			var currNode = _VirtualDom_virtualize(bodyNode);
			return _Browser_makeAnimator(initialModel, function(model)
			{
				_VirtualDom_divertHrefToApp = divertHrefToApp;
				var doc = view(model);
				var nextNode = _VirtualDom_node('body')(_List_Nil)(doc.E);
				var patches = _VirtualDom_diff(currNode, nextNode);
				bodyNode = _VirtualDom_applyPatches(bodyNode, currNode, patches, sendToApp);
				currNode = nextNode;
				_VirtualDom_divertHrefToApp = 0;
				(title !== doc.aT) && (_VirtualDom_doc.title = title = doc.aT);
			});
		}
	);
});



// ANIMATION


var _Browser_cancelAnimationFrame =
	typeof cancelAnimationFrame !== 'undefined'
		? cancelAnimationFrame
		: function(id) { clearTimeout(id); };

var _Browser_requestAnimationFrame =
	typeof requestAnimationFrame !== 'undefined'
		? requestAnimationFrame
		: function(callback) { return setTimeout(callback, 1000 / 60); };


function _Browser_makeAnimator(model, draw)
{
	draw(model);

	var state = 0;

	function updateIfNeeded()
	{
		state = state === 1
			? 0
			: ( _Browser_requestAnimationFrame(updateIfNeeded), draw(model), 1 );
	}

	return function(nextModel, isSync)
	{
		model = nextModel;

		isSync
			? ( draw(model),
				state === 2 && (state = 1)
				)
			: ( state === 0 && _Browser_requestAnimationFrame(updateIfNeeded),
				state = 2
				);
	};
}



// APPLICATION


function _Browser_application(impl)
{
	var onUrlChange = impl.dW;
	var onUrlRequest = impl.dX;
	var key = function() { key.a(onUrlChange(_Browser_getUrl())); };

	return _Browser_document({
		aQ: function(sendToApp)
		{
			key.a = sendToApp;
			_Browser_window.addEventListener('popstate', key);
			_Browser_window.navigator.userAgent.indexOf('Trident') < 0 || _Browser_window.addEventListener('hashchange', key);

			return F2(function(domNode, event)
			{
				if (!event.ctrlKey && !event.metaKey && !event.shiftKey && event.button < 1 && !domNode.target && !domNode.hasAttribute('download'))
				{
					event.preventDefault();
					var href = domNode.href;
					var curr = _Browser_getUrl();
					var next = $elm$url$Url$fromString(href).a;
					sendToApp(onUrlRequest(
						(next
							&& curr.bC === next.bC
							&& curr.dB === next.dB
							&& curr.by.a === next.by.a
						)
							? $elm$browser$Browser$Internal(next)
							: $elm$browser$Browser$External(href)
					));
				}
			});
		},
		dD: function(flags)
		{
			return A3(impl.dD, flags, _Browser_getUrl(), key);
		},
		fC: impl.fC,
		fs: impl.fs,
		eZ: impl.eZ
	});
}

function _Browser_getUrl()
{
	return $elm$url$Url$fromString(_VirtualDom_doc.location.href).a || _Debug_crash(1);
}

var _Browser_go = F2(function(key, n)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function() {
		n && history.go(n);
		key();
	}));
});

var _Browser_pushUrl = F2(function(key, url)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function() {
		history.pushState({}, '', url);
		key();
	}));
});

var _Browser_replaceUrl = F2(function(key, url)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function() {
		history.replaceState({}, '', url);
		key();
	}));
});



// GLOBAL EVENTS


var _Browser_fakeNode = { addEventListener: function() {}, removeEventListener: function() {} };
var _Browser_doc = typeof document !== 'undefined' ? document : _Browser_fakeNode;
var _Browser_window = typeof window !== 'undefined' ? window : _Browser_fakeNode;

var _Browser_on = F3(function(node, eventName, sendToSelf)
{
	return _Scheduler_spawn(_Scheduler_binding(function(callback)
	{
		function handler(event)	{ _Scheduler_rawSpawn(sendToSelf(event)); }
		node.addEventListener(eventName, handler, _VirtualDom_passiveSupported && { passive: true });
		return function() { node.removeEventListener(eventName, handler); };
	}));
});

var _Browser_decodeEvent = F2(function(decoder, event)
{
	var result = _Json_runHelp(decoder, event);
	return $elm$core$Result$isOk(result) ? $elm$core$Maybe$Just(result.a) : $elm$core$Maybe$Nothing;
});



// PAGE VISIBILITY


function _Browser_visibilityInfo()
{
	return (typeof _VirtualDom_doc.hidden !== 'undefined')
		? { dA: 'hidden', cy: 'visibilitychange' }
		:
	(typeof _VirtualDom_doc.mozHidden !== 'undefined')
		? { dA: 'mozHidden', cy: 'mozvisibilitychange' }
		:
	(typeof _VirtualDom_doc.msHidden !== 'undefined')
		? { dA: 'msHidden', cy: 'msvisibilitychange' }
		:
	(typeof _VirtualDom_doc.webkitHidden !== 'undefined')
		? { dA: 'webkitHidden', cy: 'webkitvisibilitychange' }
		: { dA: 'hidden', cy: 'visibilitychange' };
}



// ANIMATION FRAMES


function _Browser_rAF()
{
	return _Scheduler_binding(function(callback)
	{
		var id = _Browser_requestAnimationFrame(function() {
			callback(_Scheduler_succeed(Date.now()));
		});

		return function() {
			_Browser_cancelAnimationFrame(id);
		};
	});
}


function _Browser_now()
{
	return _Scheduler_binding(function(callback)
	{
		callback(_Scheduler_succeed(Date.now()));
	});
}



// DOM STUFF


function _Browser_withNode(id, doStuff)
{
	return _Scheduler_binding(function(callback)
	{
		_Browser_requestAnimationFrame(function() {
			var node = document.getElementById(id);
			callback(node
				? _Scheduler_succeed(doStuff(node))
				: _Scheduler_fail($elm$browser$Browser$Dom$NotFound(id))
			);
		});
	});
}


function _Browser_withWindow(doStuff)
{
	return _Scheduler_binding(function(callback)
	{
		_Browser_requestAnimationFrame(function() {
			callback(_Scheduler_succeed(doStuff()));
		});
	});
}


// FOCUS and BLUR


var _Browser_call = F2(function(functionName, id)
{
	return _Browser_withNode(id, function(node) {
		node[functionName]();
		return _Utils_Tuple0;
	});
});



// WINDOW VIEWPORT


function _Browser_getViewport()
{
	return {
		bH: _Browser_getScene(),
		b3: {
			b5: _Browser_window.pageXOffset,
			b6: _Browser_window.pageYOffset,
			b4: _Browser_doc.documentElement.clientWidth,
			bj: _Browser_doc.documentElement.clientHeight
		}
	};
}

function _Browser_getScene()
{
	var body = _Browser_doc.body;
	var elem = _Browser_doc.documentElement;
	return {
		b4: Math.max(body.scrollWidth, body.offsetWidth, elem.scrollWidth, elem.offsetWidth, elem.clientWidth),
		bj: Math.max(body.scrollHeight, body.offsetHeight, elem.scrollHeight, elem.offsetHeight, elem.clientHeight)
	};
}

var _Browser_setViewport = F2(function(x, y)
{
	return _Browser_withWindow(function()
	{
		_Browser_window.scroll(x, y);
		return _Utils_Tuple0;
	});
});



// ELEMENT VIEWPORT


function _Browser_getViewportOf(id)
{
	return _Browser_withNode(id, function(node)
	{
		return {
			bH: {
				b4: node.scrollWidth,
				bj: node.scrollHeight
			},
			b3: {
				b5: node.scrollLeft,
				b6: node.scrollTop,
				b4: node.clientWidth,
				bj: node.clientHeight
			}
		};
	});
}


var _Browser_setViewportOf = F3(function(id, x, y)
{
	return _Browser_withNode(id, function(node)
	{
		node.scrollLeft = x;
		node.scrollTop = y;
		return _Utils_Tuple0;
	});
});



// ELEMENT


function _Browser_getElement(id)
{
	return _Browser_withNode(id, function(node)
	{
		var rect = node.getBoundingClientRect();
		var x = _Browser_window.pageXOffset;
		var y = _Browser_window.pageYOffset;
		return {
			bH: _Browser_getScene(),
			b3: {
				b5: x,
				b6: y,
				b4: _Browser_doc.documentElement.clientWidth,
				bj: _Browser_doc.documentElement.clientHeight
			},
			da: {
				b5: x + rect.left,
				b6: y + rect.top,
				b4: rect.width,
				bj: rect.height
			}
		};
	});
}



// LOAD and RELOAD


function _Browser_reload(skipCache)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function(callback)
	{
		_VirtualDom_doc.location.reload(skipCache);
	}));
}

function _Browser_load(url)
{
	return A2($elm$core$Task$perform, $elm$core$Basics$never, _Scheduler_binding(function(callback)
	{
		try
		{
			_Browser_window.location = url;
		}
		catch(err)
		{
			// Only Firefox can throw a NS_ERROR_MALFORMED_URI exception here.
			// Other browsers reload the page, so let's be consistent about that.
			_VirtualDom_doc.location.reload(false);
		}
	}));
}


function _Url_percentEncode(string)
{
	return encodeURIComponent(string);
}

function _Url_percentDecode(string)
{
	try
	{
		return $elm$core$Maybe$Just(decodeURIComponent(string));
	}
	catch (e)
	{
		return $elm$core$Maybe$Nothing;
	}
}


// SEND REQUEST

var _Http_toTask = F3(function(router, toTask, request)
{
	return _Scheduler_binding(function(callback)
	{
		function done(response) {
			callback(toTask(request.a.a(response)));
		}

		var xhr = new XMLHttpRequest();
		xhr.addEventListener('error', function() { done($elm$http$Http$NetworkError_); });
		xhr.addEventListener('timeout', function() { done($elm$http$Http$Timeout_); });
		xhr.addEventListener('load', function() { done(_Http_toResponse(request.a.b, xhr)); });
		$elm$core$Maybe$isJust(request._) && _Http_track(router, xhr, request._.a);

		try {
			xhr.open(request.U, request.b, true);
		} catch (e) {
			return done($elm$http$Http$BadUrl_(request.b));
		}

		_Http_configureRequest(xhr, request);

		request.E.a && xhr.setRequestHeader('Content-Type', request.E.a);
		xhr.send(request.E.b);

		return function() { xhr.c = true; xhr.abort(); };
	});
});


// CONFIGURE

function _Http_configureRequest(xhr, request)
{
	for (var headers = request.S; headers.b; headers = headers.b) // WHILE_CONS
	{
		xhr.setRequestHeader(headers.a.a, headers.a.b);
	}
	xhr.timeout = request.Z.a || 0;
	xhr.responseType = request.a.d;
	xhr.withCredentials = request.ce;
}


// RESPONSES

function _Http_toResponse(toBody, xhr)
{
	return A2(
		200 <= xhr.status && xhr.status < 300 ? $elm$http$Http$GoodStatus_ : $elm$http$Http$BadStatus_,
		_Http_toMetadata(xhr),
		toBody(xhr.response)
	);
}


// METADATA

function _Http_toMetadata(xhr)
{
	return {
		b: xhr.responseURL,
		eT: xhr.status,
		eU: xhr.statusText,
		S: _Http_parseHeaders(xhr.getAllResponseHeaders())
	};
}


// HEADERS

function _Http_parseHeaders(rawHeaders)
{
	if (!rawHeaders)
	{
		return $elm$core$Dict$empty;
	}

	var headers = $elm$core$Dict$empty;
	var headerPairs = rawHeaders.split('\r\n');
	for (var i = headerPairs.length; i--; )
	{
		var headerPair = headerPairs[i];
		var index = headerPair.indexOf(': ');
		if (index > 0)
		{
			var key = headerPair.substring(0, index);
			var value = headerPair.substring(index + 2);

			headers = A3($elm$core$Dict$update, key, function(oldValue) {
				return $elm$core$Maybe$Just($elm$core$Maybe$isJust(oldValue)
					? value + ', ' + oldValue.a
					: value
				);
			}, headers);
		}
	}
	return headers;
}


// EXPECT

var _Http_expect = F3(function(type, toBody, toValue)
{
	return {
		$: 0,
		d: type,
		b: toBody,
		a: toValue
	};
});

var _Http_mapExpect = F2(function(func, expect)
{
	return {
		$: 0,
		d: expect.d,
		b: expect.b,
		a: function(x) { return func(expect.a(x)); }
	};
});

function _Http_toDataView(arrayBuffer)
{
	return new DataView(arrayBuffer);
}


// BODY and PARTS

var _Http_emptyBody = { $: 0 };
var _Http_pair = F2(function(a, b) { return { $: 0, a: a, b: b }; });

function _Http_toFormData(parts)
{
	for (var formData = new FormData(); parts.b; parts = parts.b) // WHILE_CONS
	{
		var part = parts.a;
		formData.append(part.a, part.b);
	}
	return formData;
}

var _Http_bytesToBlob = F2(function(mime, bytes)
{
	return new Blob([bytes], { type: mime });
});


// PROGRESS

function _Http_track(router, xhr, tracker)
{
	// TODO check out lengthComputable on loadstart event

	xhr.upload.addEventListener('progress', function(event) {
		if (xhr.c) { return; }
		_Scheduler_rawSpawn(A2($elm$core$Platform$sendToSelf, router, _Utils_Tuple2(tracker, $elm$http$Http$Sending({
			eD: event.loaded,
			bL: event.total
		}))));
	});
	xhr.addEventListener('progress', function(event) {
		if (xhr.c) { return; }
		_Scheduler_rawSpawn(A2($elm$core$Platform$sendToSelf, router, _Utils_Tuple2(tracker, $elm$http$Http$Receiving({
			eo: event.loaded,
			bL: event.lengthComputable ? $elm$core$Maybe$Just(event.total) : $elm$core$Maybe$Nothing
		}))));
	});
}var $author$project$Types$ClickedLink = function (a) {
	return {$: 26, a: a};
};
var $author$project$Types$CopyDone = function (a) {
	return {$: 24, a: a};
};
var $author$project$Types$UrlChanged = function (a) {
	return {$: 25, a: a};
};
var $elm$core$Basics$EQ = 1;
var $elm$core$Basics$GT = 2;
var $elm$core$Basics$LT = 0;
var $elm$core$List$cons = _List_cons;
var $elm$core$Dict$foldr = F3(
	function (func, acc, t) {
		foldr:
		while (true) {
			if (t.$ === -2) {
				return acc;
			} else {
				var key = t.b;
				var value = t.c;
				var left = t.d;
				var right = t.e;
				var $temp$func = func,
					$temp$acc = A3(
					func,
					key,
					value,
					A3($elm$core$Dict$foldr, func, acc, right)),
					$temp$t = left;
				func = $temp$func;
				acc = $temp$acc;
				t = $temp$t;
				continue foldr;
			}
		}
	});
var $elm$core$Dict$toList = function (dict) {
	return A3(
		$elm$core$Dict$foldr,
		F3(
			function (key, value, list) {
				return A2(
					$elm$core$List$cons,
					_Utils_Tuple2(key, value),
					list);
			}),
		_List_Nil,
		dict);
};
var $elm$core$Dict$keys = function (dict) {
	return A3(
		$elm$core$Dict$foldr,
		F3(
			function (key, value, keyList) {
				return A2($elm$core$List$cons, key, keyList);
			}),
		_List_Nil,
		dict);
};
var $elm$core$Set$toList = function (_v0) {
	var dict = _v0;
	return $elm$core$Dict$keys(dict);
};
var $elm$core$Elm$JsArray$foldr = _JsArray_foldr;
var $elm$core$Array$foldr = F3(
	function (func, baseCase, _v0) {
		var tree = _v0.c;
		var tail = _v0.d;
		var helper = F2(
			function (node, acc) {
				if (!node.$) {
					var subTree = node.a;
					return A3($elm$core$Elm$JsArray$foldr, helper, acc, subTree);
				} else {
					var values = node.a;
					return A3($elm$core$Elm$JsArray$foldr, func, acc, values);
				}
			});
		return A3(
			$elm$core$Elm$JsArray$foldr,
			helper,
			A3($elm$core$Elm$JsArray$foldr, func, baseCase, tail),
			tree);
	});
var $elm$core$Array$toList = function (array) {
	return A3($elm$core$Array$foldr, $elm$core$List$cons, _List_Nil, array);
};
var $elm$core$Result$Err = function (a) {
	return {$: 1, a: a};
};
var $elm$json$Json$Decode$Failure = F2(
	function (a, b) {
		return {$: 3, a: a, b: b};
	});
var $elm$json$Json$Decode$Field = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$json$Json$Decode$Index = F2(
	function (a, b) {
		return {$: 1, a: a, b: b};
	});
var $elm$core$Result$Ok = function (a) {
	return {$: 0, a: a};
};
var $elm$json$Json$Decode$OneOf = function (a) {
	return {$: 2, a: a};
};
var $elm$core$Basics$False = 1;
var $elm$core$Basics$add = _Basics_add;
var $elm$core$Maybe$Just = function (a) {
	return {$: 0, a: a};
};
var $elm$core$Maybe$Nothing = {$: 1};
var $elm$core$String$all = _String_all;
var $elm$core$Basics$and = _Basics_and;
var $elm$core$Basics$append = _Utils_append;
var $elm$json$Json$Encode$encode = _Json_encode;
var $elm$core$String$fromInt = _String_fromNumber;
var $elm$core$String$join = F2(
	function (sep, chunks) {
		return A2(
			_String_join,
			sep,
			_List_toArray(chunks));
	});
var $elm$core$String$split = F2(
	function (sep, string) {
		return _List_fromArray(
			A2(_String_split, sep, string));
	});
var $elm$json$Json$Decode$indent = function (str) {
	return A2(
		$elm$core$String$join,
		'\n    ',
		A2($elm$core$String$split, '\n', str));
};
var $elm$core$List$foldl = F3(
	function (func, acc, list) {
		foldl:
		while (true) {
			if (!list.b) {
				return acc;
			} else {
				var x = list.a;
				var xs = list.b;
				var $temp$func = func,
					$temp$acc = A2(func, x, acc),
					$temp$list = xs;
				func = $temp$func;
				acc = $temp$acc;
				list = $temp$list;
				continue foldl;
			}
		}
	});
var $elm$core$List$length = function (xs) {
	return A3(
		$elm$core$List$foldl,
		F2(
			function (_v0, i) {
				return i + 1;
			}),
		0,
		xs);
};
var $elm$core$List$map2 = _List_map2;
var $elm$core$Basics$le = _Utils_le;
var $elm$core$Basics$sub = _Basics_sub;
var $elm$core$List$rangeHelp = F3(
	function (lo, hi, list) {
		rangeHelp:
		while (true) {
			if (_Utils_cmp(lo, hi) < 1) {
				var $temp$lo = lo,
					$temp$hi = hi - 1,
					$temp$list = A2($elm$core$List$cons, hi, list);
				lo = $temp$lo;
				hi = $temp$hi;
				list = $temp$list;
				continue rangeHelp;
			} else {
				return list;
			}
		}
	});
var $elm$core$List$range = F2(
	function (lo, hi) {
		return A3($elm$core$List$rangeHelp, lo, hi, _List_Nil);
	});
var $elm$core$List$indexedMap = F2(
	function (f, xs) {
		return A3(
			$elm$core$List$map2,
			f,
			A2(
				$elm$core$List$range,
				0,
				$elm$core$List$length(xs) - 1),
			xs);
	});
var $elm$core$Char$toCode = _Char_toCode;
var $elm$core$Char$isLower = function (_char) {
	var code = $elm$core$Char$toCode(_char);
	return (97 <= code) && (code <= 122);
};
var $elm$core$Char$isUpper = function (_char) {
	var code = $elm$core$Char$toCode(_char);
	return (code <= 90) && (65 <= code);
};
var $elm$core$Basics$or = _Basics_or;
var $elm$core$Char$isAlpha = function (_char) {
	return $elm$core$Char$isLower(_char) || $elm$core$Char$isUpper(_char);
};
var $elm$core$Char$isDigit = function (_char) {
	var code = $elm$core$Char$toCode(_char);
	return (code <= 57) && (48 <= code);
};
var $elm$core$Char$isAlphaNum = function (_char) {
	return $elm$core$Char$isLower(_char) || ($elm$core$Char$isUpper(_char) || $elm$core$Char$isDigit(_char));
};
var $elm$core$List$reverse = function (list) {
	return A3($elm$core$List$foldl, $elm$core$List$cons, _List_Nil, list);
};
var $elm$core$String$uncons = _String_uncons;
var $elm$json$Json$Decode$errorOneOf = F2(
	function (i, error) {
		return '\n\n(' + ($elm$core$String$fromInt(i + 1) + (') ' + $elm$json$Json$Decode$indent(
			$elm$json$Json$Decode$errorToString(error))));
	});
var $elm$json$Json$Decode$errorToString = function (error) {
	return A2($elm$json$Json$Decode$errorToStringHelp, error, _List_Nil);
};
var $elm$json$Json$Decode$errorToStringHelp = F2(
	function (error, context) {
		errorToStringHelp:
		while (true) {
			switch (error.$) {
				case 0:
					var f = error.a;
					var err = error.b;
					var isSimple = function () {
						var _v1 = $elm$core$String$uncons(f);
						if (_v1.$ === 1) {
							return false;
						} else {
							var _v2 = _v1.a;
							var _char = _v2.a;
							var rest = _v2.b;
							return $elm$core$Char$isAlpha(_char) && A2($elm$core$String$all, $elm$core$Char$isAlphaNum, rest);
						}
					}();
					var fieldName = isSimple ? ('.' + f) : ('[\'' + (f + '\']'));
					var $temp$error = err,
						$temp$context = A2($elm$core$List$cons, fieldName, context);
					error = $temp$error;
					context = $temp$context;
					continue errorToStringHelp;
				case 1:
					var i = error.a;
					var err = error.b;
					var indexName = '[' + ($elm$core$String$fromInt(i) + ']');
					var $temp$error = err,
						$temp$context = A2($elm$core$List$cons, indexName, context);
					error = $temp$error;
					context = $temp$context;
					continue errorToStringHelp;
				case 2:
					var errors = error.a;
					if (!errors.b) {
						return 'Ran into a Json.Decode.oneOf with no possibilities' + function () {
							if (!context.b) {
								return '!';
							} else {
								return ' at json' + A2(
									$elm$core$String$join,
									'',
									$elm$core$List$reverse(context));
							}
						}();
					} else {
						if (!errors.b.b) {
							var err = errors.a;
							var $temp$error = err,
								$temp$context = context;
							error = $temp$error;
							context = $temp$context;
							continue errorToStringHelp;
						} else {
							var starter = function () {
								if (!context.b) {
									return 'Json.Decode.oneOf';
								} else {
									return 'The Json.Decode.oneOf at json' + A2(
										$elm$core$String$join,
										'',
										$elm$core$List$reverse(context));
								}
							}();
							var introduction = starter + (' failed in the following ' + ($elm$core$String$fromInt(
								$elm$core$List$length(errors)) + ' ways:'));
							return A2(
								$elm$core$String$join,
								'\n\n',
								A2(
									$elm$core$List$cons,
									introduction,
									A2($elm$core$List$indexedMap, $elm$json$Json$Decode$errorOneOf, errors)));
						}
					}
				default:
					var msg = error.a;
					var json = error.b;
					var introduction = function () {
						if (!context.b) {
							return 'Problem with the given value:\n\n';
						} else {
							return 'Problem with the value at json' + (A2(
								$elm$core$String$join,
								'',
								$elm$core$List$reverse(context)) + ':\n\n    ');
						}
					}();
					return introduction + ($elm$json$Json$Decode$indent(
						A2($elm$json$Json$Encode$encode, 4, json)) + ('\n\n' + msg));
			}
		}
	});
var $elm$core$Array$branchFactor = 32;
var $elm$core$Array$Array_elm_builtin = F4(
	function (a, b, c, d) {
		return {$: 0, a: a, b: b, c: c, d: d};
	});
var $elm$core$Elm$JsArray$empty = _JsArray_empty;
var $elm$core$Basics$ceiling = _Basics_ceiling;
var $elm$core$Basics$fdiv = _Basics_fdiv;
var $elm$core$Basics$logBase = F2(
	function (base, number) {
		return _Basics_log(number) / _Basics_log(base);
	});
var $elm$core$Basics$toFloat = _Basics_toFloat;
var $elm$core$Array$shiftStep = $elm$core$Basics$ceiling(
	A2($elm$core$Basics$logBase, 2, $elm$core$Array$branchFactor));
var $elm$core$Array$empty = A4($elm$core$Array$Array_elm_builtin, 0, $elm$core$Array$shiftStep, $elm$core$Elm$JsArray$empty, $elm$core$Elm$JsArray$empty);
var $elm$core$Elm$JsArray$initialize = _JsArray_initialize;
var $elm$core$Array$Leaf = function (a) {
	return {$: 1, a: a};
};
var $elm$core$Basics$apL = F2(
	function (f, x) {
		return f(x);
	});
var $elm$core$Basics$apR = F2(
	function (x, f) {
		return f(x);
	});
var $elm$core$Basics$eq = _Utils_equal;
var $elm$core$Basics$floor = _Basics_floor;
var $elm$core$Elm$JsArray$length = _JsArray_length;
var $elm$core$Basics$gt = _Utils_gt;
var $elm$core$Basics$max = F2(
	function (x, y) {
		return (_Utils_cmp(x, y) > 0) ? x : y;
	});
var $elm$core$Basics$mul = _Basics_mul;
var $elm$core$Array$SubTree = function (a) {
	return {$: 0, a: a};
};
var $elm$core$Elm$JsArray$initializeFromList = _JsArray_initializeFromList;
var $elm$core$Array$compressNodes = F2(
	function (nodes, acc) {
		compressNodes:
		while (true) {
			var _v0 = A2($elm$core$Elm$JsArray$initializeFromList, $elm$core$Array$branchFactor, nodes);
			var node = _v0.a;
			var remainingNodes = _v0.b;
			var newAcc = A2(
				$elm$core$List$cons,
				$elm$core$Array$SubTree(node),
				acc);
			if (!remainingNodes.b) {
				return $elm$core$List$reverse(newAcc);
			} else {
				var $temp$nodes = remainingNodes,
					$temp$acc = newAcc;
				nodes = $temp$nodes;
				acc = $temp$acc;
				continue compressNodes;
			}
		}
	});
var $elm$core$Tuple$first = function (_v0) {
	var x = _v0.a;
	return x;
};
var $elm$core$Array$treeFromBuilder = F2(
	function (nodeList, nodeListSize) {
		treeFromBuilder:
		while (true) {
			var newNodeSize = $elm$core$Basics$ceiling(nodeListSize / $elm$core$Array$branchFactor);
			if (newNodeSize === 1) {
				return A2($elm$core$Elm$JsArray$initializeFromList, $elm$core$Array$branchFactor, nodeList).a;
			} else {
				var $temp$nodeList = A2($elm$core$Array$compressNodes, nodeList, _List_Nil),
					$temp$nodeListSize = newNodeSize;
				nodeList = $temp$nodeList;
				nodeListSize = $temp$nodeListSize;
				continue treeFromBuilder;
			}
		}
	});
var $elm$core$Array$builderToArray = F2(
	function (reverseNodeList, builder) {
		if (!builder.c) {
			return A4(
				$elm$core$Array$Array_elm_builtin,
				$elm$core$Elm$JsArray$length(builder.f),
				$elm$core$Array$shiftStep,
				$elm$core$Elm$JsArray$empty,
				builder.f);
		} else {
			var treeLen = builder.c * $elm$core$Array$branchFactor;
			var depth = $elm$core$Basics$floor(
				A2($elm$core$Basics$logBase, $elm$core$Array$branchFactor, treeLen - 1));
			var correctNodeList = reverseNodeList ? $elm$core$List$reverse(builder.g) : builder.g;
			var tree = A2($elm$core$Array$treeFromBuilder, correctNodeList, builder.c);
			return A4(
				$elm$core$Array$Array_elm_builtin,
				$elm$core$Elm$JsArray$length(builder.f) + treeLen,
				A2($elm$core$Basics$max, 5, depth * $elm$core$Array$shiftStep),
				tree,
				builder.f);
		}
	});
var $elm$core$Basics$idiv = _Basics_idiv;
var $elm$core$Basics$lt = _Utils_lt;
var $elm$core$Array$initializeHelp = F5(
	function (fn, fromIndex, len, nodeList, tail) {
		initializeHelp:
		while (true) {
			if (fromIndex < 0) {
				return A2(
					$elm$core$Array$builderToArray,
					false,
					{g: nodeList, c: (len / $elm$core$Array$branchFactor) | 0, f: tail});
			} else {
				var leaf = $elm$core$Array$Leaf(
					A3($elm$core$Elm$JsArray$initialize, $elm$core$Array$branchFactor, fromIndex, fn));
				var $temp$fn = fn,
					$temp$fromIndex = fromIndex - $elm$core$Array$branchFactor,
					$temp$len = len,
					$temp$nodeList = A2($elm$core$List$cons, leaf, nodeList),
					$temp$tail = tail;
				fn = $temp$fn;
				fromIndex = $temp$fromIndex;
				len = $temp$len;
				nodeList = $temp$nodeList;
				tail = $temp$tail;
				continue initializeHelp;
			}
		}
	});
var $elm$core$Basics$remainderBy = _Basics_remainderBy;
var $elm$core$Array$initialize = F2(
	function (len, fn) {
		if (len <= 0) {
			return $elm$core$Array$empty;
		} else {
			var tailLen = len % $elm$core$Array$branchFactor;
			var tail = A3($elm$core$Elm$JsArray$initialize, tailLen, len - tailLen, fn);
			var initialFromIndex = (len - tailLen) - $elm$core$Array$branchFactor;
			return A5($elm$core$Array$initializeHelp, fn, initialFromIndex, len, _List_Nil, tail);
		}
	});
var $elm$core$Basics$True = 0;
var $elm$core$Result$isOk = function (result) {
	if (!result.$) {
		return true;
	} else {
		return false;
	}
};
var $elm$json$Json$Decode$map = _Json_map1;
var $elm$json$Json$Decode$map2 = _Json_map2;
var $elm$json$Json$Decode$succeed = _Json_succeed;
var $elm$virtual_dom$VirtualDom$toHandlerInt = function (handler) {
	switch (handler.$) {
		case 0:
			return 0;
		case 1:
			return 1;
		case 2:
			return 2;
		default:
			return 3;
	}
};
var $elm$browser$Browser$External = function (a) {
	return {$: 1, a: a};
};
var $elm$browser$Browser$Internal = function (a) {
	return {$: 0, a: a};
};
var $elm$core$Basics$identity = function (x) {
	return x;
};
var $elm$browser$Browser$Dom$NotFound = $elm$core$Basics$identity;
var $elm$url$Url$Http = 0;
var $elm$url$Url$Https = 1;
var $elm$url$Url$Url = F6(
	function (protocol, host, port_, path, query, fragment) {
		return {ba: fragment, dB: host, p: path, by: port_, bC: protocol, e: query};
	});
var $elm$core$String$contains = _String_contains;
var $elm$core$String$length = _String_length;
var $elm$core$String$slice = _String_slice;
var $elm$core$String$dropLeft = F2(
	function (n, string) {
		return (n < 1) ? string : A3(
			$elm$core$String$slice,
			n,
			$elm$core$String$length(string),
			string);
	});
var $elm$core$String$indexes = _String_indexes;
var $elm$core$String$isEmpty = function (string) {
	return string === '';
};
var $elm$core$String$left = F2(
	function (n, string) {
		return (n < 1) ? '' : A3($elm$core$String$slice, 0, n, string);
	});
var $elm$core$String$toInt = _String_toInt;
var $elm$url$Url$chompBeforePath = F5(
	function (protocol, path, params, frag, str) {
		if ($elm$core$String$isEmpty(str) || A2($elm$core$String$contains, '@', str)) {
			return $elm$core$Maybe$Nothing;
		} else {
			var _v0 = A2($elm$core$String$indexes, ':', str);
			if (!_v0.b) {
				return $elm$core$Maybe$Just(
					A6($elm$url$Url$Url, protocol, str, $elm$core$Maybe$Nothing, path, params, frag));
			} else {
				if (!_v0.b.b) {
					var i = _v0.a;
					var _v1 = $elm$core$String$toInt(
						A2($elm$core$String$dropLeft, i + 1, str));
					if (_v1.$ === 1) {
						return $elm$core$Maybe$Nothing;
					} else {
						var port_ = _v1;
						return $elm$core$Maybe$Just(
							A6(
								$elm$url$Url$Url,
								protocol,
								A2($elm$core$String$left, i, str),
								port_,
								path,
								params,
								frag));
					}
				} else {
					return $elm$core$Maybe$Nothing;
				}
			}
		}
	});
var $elm$url$Url$chompBeforeQuery = F4(
	function (protocol, params, frag, str) {
		if ($elm$core$String$isEmpty(str)) {
			return $elm$core$Maybe$Nothing;
		} else {
			var _v0 = A2($elm$core$String$indexes, '/', str);
			if (!_v0.b) {
				return A5($elm$url$Url$chompBeforePath, protocol, '/', params, frag, str);
			} else {
				var i = _v0.a;
				return A5(
					$elm$url$Url$chompBeforePath,
					protocol,
					A2($elm$core$String$dropLeft, i, str),
					params,
					frag,
					A2($elm$core$String$left, i, str));
			}
		}
	});
var $elm$url$Url$chompBeforeFragment = F3(
	function (protocol, frag, str) {
		if ($elm$core$String$isEmpty(str)) {
			return $elm$core$Maybe$Nothing;
		} else {
			var _v0 = A2($elm$core$String$indexes, '?', str);
			if (!_v0.b) {
				return A4($elm$url$Url$chompBeforeQuery, protocol, $elm$core$Maybe$Nothing, frag, str);
			} else {
				var i = _v0.a;
				return A4(
					$elm$url$Url$chompBeforeQuery,
					protocol,
					$elm$core$Maybe$Just(
						A2($elm$core$String$dropLeft, i + 1, str)),
					frag,
					A2($elm$core$String$left, i, str));
			}
		}
	});
var $elm$url$Url$chompAfterProtocol = F2(
	function (protocol, str) {
		if ($elm$core$String$isEmpty(str)) {
			return $elm$core$Maybe$Nothing;
		} else {
			var _v0 = A2($elm$core$String$indexes, '#', str);
			if (!_v0.b) {
				return A3($elm$url$Url$chompBeforeFragment, protocol, $elm$core$Maybe$Nothing, str);
			} else {
				var i = _v0.a;
				return A3(
					$elm$url$Url$chompBeforeFragment,
					protocol,
					$elm$core$Maybe$Just(
						A2($elm$core$String$dropLeft, i + 1, str)),
					A2($elm$core$String$left, i, str));
			}
		}
	});
var $elm$core$String$startsWith = _String_startsWith;
var $elm$url$Url$fromString = function (str) {
	return A2($elm$core$String$startsWith, 'http://', str) ? A2(
		$elm$url$Url$chompAfterProtocol,
		0,
		A2($elm$core$String$dropLeft, 7, str)) : (A2($elm$core$String$startsWith, 'https://', str) ? A2(
		$elm$url$Url$chompAfterProtocol,
		1,
		A2($elm$core$String$dropLeft, 8, str)) : $elm$core$Maybe$Nothing);
};
var $elm$core$Basics$never = function (_v0) {
	never:
	while (true) {
		var nvr = _v0;
		var $temp$_v0 = nvr;
		_v0 = $temp$_v0;
		continue never;
	}
};
var $elm$core$Task$Perform = $elm$core$Basics$identity;
var $elm$core$Task$succeed = _Scheduler_succeed;
var $elm$core$Task$init = $elm$core$Task$succeed(0);
var $elm$core$List$foldrHelper = F4(
	function (fn, acc, ctr, ls) {
		if (!ls.b) {
			return acc;
		} else {
			var a = ls.a;
			var r1 = ls.b;
			if (!r1.b) {
				return A2(fn, a, acc);
			} else {
				var b = r1.a;
				var r2 = r1.b;
				if (!r2.b) {
					return A2(
						fn,
						a,
						A2(fn, b, acc));
				} else {
					var c = r2.a;
					var r3 = r2.b;
					if (!r3.b) {
						return A2(
							fn,
							a,
							A2(
								fn,
								b,
								A2(fn, c, acc)));
					} else {
						var d = r3.a;
						var r4 = r3.b;
						var res = (ctr > 500) ? A3(
							$elm$core$List$foldl,
							fn,
							acc,
							$elm$core$List$reverse(r4)) : A4($elm$core$List$foldrHelper, fn, acc, ctr + 1, r4);
						return A2(
							fn,
							a,
							A2(
								fn,
								b,
								A2(
									fn,
									c,
									A2(fn, d, res))));
					}
				}
			}
		}
	});
var $elm$core$List$foldr = F3(
	function (fn, acc, ls) {
		return A4($elm$core$List$foldrHelper, fn, acc, 0, ls);
	});
var $elm$core$List$map = F2(
	function (f, xs) {
		return A3(
			$elm$core$List$foldr,
			F2(
				function (x, acc) {
					return A2(
						$elm$core$List$cons,
						f(x),
						acc);
				}),
			_List_Nil,
			xs);
	});
var $elm$core$Task$andThen = _Scheduler_andThen;
var $elm$core$Task$map = F2(
	function (func, taskA) {
		return A2(
			$elm$core$Task$andThen,
			function (a) {
				return $elm$core$Task$succeed(
					func(a));
			},
			taskA);
	});
var $elm$core$Task$map2 = F3(
	function (func, taskA, taskB) {
		return A2(
			$elm$core$Task$andThen,
			function (a) {
				return A2(
					$elm$core$Task$andThen,
					function (b) {
						return $elm$core$Task$succeed(
							A2(func, a, b));
					},
					taskB);
			},
			taskA);
	});
var $elm$core$Task$sequence = function (tasks) {
	return A3(
		$elm$core$List$foldr,
		$elm$core$Task$map2($elm$core$List$cons),
		$elm$core$Task$succeed(_List_Nil),
		tasks);
};
var $elm$core$Platform$sendToApp = _Platform_sendToApp;
var $elm$core$Task$spawnCmd = F2(
	function (router, _v0) {
		var task = _v0;
		return _Scheduler_spawn(
			A2(
				$elm$core$Task$andThen,
				$elm$core$Platform$sendToApp(router),
				task));
	});
var $elm$core$Task$onEffects = F3(
	function (router, commands, state) {
		return A2(
			$elm$core$Task$map,
			function (_v0) {
				return 0;
			},
			$elm$core$Task$sequence(
				A2(
					$elm$core$List$map,
					$elm$core$Task$spawnCmd(router),
					commands)));
	});
var $elm$core$Task$onSelfMsg = F3(
	function (_v0, _v1, _v2) {
		return $elm$core$Task$succeed(0);
	});
var $elm$core$Task$cmdMap = F2(
	function (tagger, _v0) {
		var task = _v0;
		return A2($elm$core$Task$map, tagger, task);
	});
_Platform_effectManagers['Task'] = _Platform_createManager($elm$core$Task$init, $elm$core$Task$onEffects, $elm$core$Task$onSelfMsg, $elm$core$Task$cmdMap);
var $elm$core$Task$command = _Platform_leaf('Task');
var $elm$core$Task$perform = F2(
	function (toMessage, task) {
		return $elm$core$Task$command(
			A2($elm$core$Task$map, toMessage, task));
	});
var $elm$browser$Browser$application = _Browser_application;
var $elm$json$Json$Decode$bool = _Json_decodeBool;
var $author$project$Main$copyDone = _Platform_incomingPort('copyDone', $elm$json$Json$Decode$bool);
var $author$project$Types$ByDownloads = 0;
var $author$project$Types$ByScore = 1;
var $author$project$Types$GotAllPackages = function (a) {
	return {$: 2, a: a};
};
var $author$project$Types$GotHealth = function (a) {
	return {$: 1, a: a};
};
var $author$project$Types$GotLeaderboard = function (a) {
	return {$: 8, a: a};
};
var $author$project$Types$GotMe = function (a) {
	return {$: 33, a: a};
};
var $author$project$Types$GotTokens = function (a) {
	return {$: 36, a: a};
};
var $author$project$Types$GotToolchains = function (a) {
	return {$: 11, a: a};
};
var $author$project$Types$GotTransparencyLog = function (a) {
	return {$: 12, a: a};
};
var $author$project$Types$Rankings = {$: 2};
var $author$project$Types$Ready = F2(
	function (a, b) {
		return {$: 2, a: a, b: b};
	});
var $elm$core$Platform$Cmd$batch = _Platform_batch;
var $author$project$Types$TabBenchmarks = 2;
var $author$project$Types$TabCertificate = 1;
var $author$project$Types$TabDeps = 3;
var $author$project$Types$TabReadme = 0;
var $author$project$Types$TabVersions = 4;
var $elm$core$Maybe$withDefault = F2(
	function (_default, maybe) {
		if (!maybe.$) {
			var value = maybe.a;
			return value;
		} else {
			return _default;
		}
	});
var $author$project$Main$extractQuery = function (url) {
	var fragQuery = function () {
		var _v0 = url.ba;
		if (!_v0.$) {
			var frag = _v0.a;
			var _v1 = A2($elm$core$String$split, '?', frag);
			if (_v1.b) {
				var rest = _v1.b;
				return A2($elm$core$String$join, '?', rest);
			} else {
				return '';
			}
		} else {
			return '';
		}
	}();
	return $elm$core$String$isEmpty(fragQuery) ? A2($elm$core$Maybe$withDefault, '', url.e) : fragQuery;
};
var $elm$core$Basics$not = _Basics_not;
var $elm$core$List$filter = F2(
	function (isGood, list) {
		return A3(
			$elm$core$List$foldr,
			F2(
				function (x, xs) {
					return isGood(x) ? A2($elm$core$List$cons, x, xs) : xs;
				}),
			_List_Nil,
			list);
	});
var $elm$core$List$head = function (list) {
	if (list.b) {
		var x = list.a;
		var xs = list.b;
		return $elm$core$Maybe$Just(x);
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $elm$core$Maybe$map = F2(
	function (f, maybe) {
		if (!maybe.$) {
			var value = maybe.a;
			return $elm$core$Maybe$Just(
				f(value));
		} else {
			return $elm$core$Maybe$Nothing;
		}
	});
var $elm$core$Tuple$second = function (_v0) {
	var y = _v0.b;
	return y;
};
var $author$project$Main$paramValue = F2(
	function (pairs, k) {
		return A2(
			$elm$core$Maybe$withDefault,
			'',
			A2(
				$elm$core$Maybe$map,
				$elm$core$Tuple$second,
				$elm$core$List$head(
					A2(
						$elm$core$List$filter,
						function (_v0) {
							var pk = _v0.a;
							return _Utils_eq(pk, k);
						},
						pairs))));
	});
var $elm$core$List$maybeCons = F3(
	function (f, mx, xs) {
		var _v0 = f(mx);
		if (!_v0.$) {
			var x = _v0.a;
			return A2($elm$core$List$cons, x, xs);
		} else {
			return xs;
		}
	});
var $elm$core$List$filterMap = F2(
	function (f, xs) {
		return A3(
			$elm$core$List$foldr,
			$elm$core$List$maybeCons(f),
			_List_Nil,
			xs);
	});
var $elm$core$String$trim = _String_trim;
var $author$project$Main$parseQueryPairs = function (query) {
	return A2(
		$elm$core$List$filterMap,
		function (part) {
			var _v0 = A2($elm$core$String$split, '=', part);
			if (_v0.b && _v0.b.b) {
				var k = _v0.a;
				var _v1 = _v0.b;
				var v = _v1.a;
				return (!$elm$core$String$isEmpty(k)) ? $elm$core$Maybe$Just(
					_Utils_Tuple2(
						$elm$core$String$trim(k),
						$elm$core$String$trim(v))) : $elm$core$Maybe$Nothing;
			} else {
				return $elm$core$Maybe$Nothing;
			}
		},
		A2($elm$core$String$split, '&', query));
};
var $author$project$Types$Account = {$: 10};
var $author$project$Types$AdvisoriesPage = {$: 13};
var $author$project$Types$Benchmarks = {$: 3};
var $author$project$Types$BuilderRoute = function (a) {
	return {$: 14, a: a};
};
var $author$project$Types$Crater = {$: 11};
var $author$project$Types$Gold = {$: 12};
var $author$project$Types$Home = {$: 0};
var $author$project$Types$Programs = {$: 4};
var $author$project$Types$QuickStart = {$: 9};
var $author$project$Types$Roots = {$: 5};
var $author$project$Types$SeedDetail = function (a) {
	return {$: 6, a: a};
};
var $author$project$Types$SeedsList = {$: 1};
var $author$project$Types$Toolchains = {$: 7};
var $author$project$Types$TransparencyLog = {$: 8};
var $elm$core$String$concat = function (strings) {
	return A2($elm$core$String$join, '', strings);
};
var $elm$url$Url$percentDecode = _Url_percentDecode;
var $elm$core$List$any = F2(
	function (isOkay, list) {
		any:
		while (true) {
			if (!list.b) {
				return false;
			} else {
				var x = list.a;
				var xs = list.b;
				if (isOkay(x)) {
					return true;
				} else {
					var $temp$isOkay = isOkay,
						$temp$list = xs;
					isOkay = $temp$isOkay;
					list = $temp$list;
					continue any;
				}
			}
		}
	});
var $elm$core$List$member = F2(
	function (x, xs) {
		return A2(
			$elm$core$List$any,
			function (a) {
				return _Utils_eq(a, x);
			},
			xs);
	});
var $author$project$Main$uniqueKeepOrder = function (xs) {
	var step = F2(
		function (x, _v0) {
			var seen = _v0.a;
			var acc = _v0.b;
			return A2($elm$core$List$member, x, seen) ? _Utils_Tuple2(seen, acc) : _Utils_Tuple2(
				A2($elm$core$List$cons, x, seen),
				A2($elm$core$List$cons, x, acc));
		});
	return $elm$core$List$reverse(
		A3(
			$elm$core$List$foldl,
			step,
			_Utils_Tuple2(_List_Nil, _List_Nil),
			xs).b);
};
var $author$project$Main$parseBuilderPkgs = function (raw) {
	var _v0 = A2($elm$core$String$split, '?', raw);
	if (_v0.b) {
		var rest = _v0.b;
		return $author$project$Main$uniqueKeepOrder(
			A2(
				$elm$core$List$filter,
				function (n) {
					return !$elm$core$String$isEmpty(n);
				},
				A2(
					$elm$core$List$map,
					$elm$core$String$trim,
					A2(
						$elm$core$String$split,
						',',
						A2(
							$elm$core$Maybe$withDefault,
							'',
							$elm$url$Url$percentDecode(
								$elm$core$String$concat(
									A2(
										$elm$core$List$filterMap,
										function (part) {
											var _v1 = A2($elm$core$String$split, '=', part);
											if (_v1.b && _v1.b.b) {
												var k = _v1.a;
												var _v2 = _v1.b;
												var v = _v2.a;
												return A2($elm$core$String$startsWith, 'pkgs', k) ? $elm$core$Maybe$Just(v) : $elm$core$Maybe$Nothing;
											} else {
												return $elm$core$Maybe$Nothing;
											}
										},
										A2(
											$elm$core$String$split,
											'&',
											A2($elm$core$String$join, '?', rest))))))))));
	} else {
		return _List_Nil;
	}
};
var $author$project$Main$parseRoute = function (url) {
	var pathWithQuery = _Utils_ap(
		url.p,
		A2(
			$elm$core$Maybe$withDefault,
			'',
			A2(
				$elm$core$Maybe$map,
				function (q) {
					return '?' + q;
				},
				url.e)));
	var raw = function () {
		var _v4 = url.ba;
		if (!_v4.$) {
			var frag = _v4.a;
			return $elm$core$String$isEmpty(frag) ? pathWithQuery : frag;
		} else {
			return pathWithQuery;
		}
	}();
	var cleaned = A2(
		$elm$core$List$filter,
		function (s) {
			return !$elm$core$String$isEmpty(s);
		},
		A2(
			$elm$core$String$split,
			'/',
			A2(
				$elm$core$Maybe$withDefault,
				'',
				$elm$core$List$head(
					A2(
						$elm$core$String$split,
						'?',
						$elm$core$String$trim(raw))))));
	_v0$21:
	while (true) {
		if (!cleaned.b) {
			return $author$project$Types$Home;
		} else {
			if (!cleaned.b.b) {
				switch (cleaned.a) {
					case 'seeds':
						return $author$project$Types$SeedsList;
					case 'rankings':
						return $author$project$Types$Rankings;
					case 'benchmarks':
						return $author$project$Types$Benchmarks;
					case 'programs':
						return $author$project$Types$Programs;
					case 'roots':
						return $author$project$Types$Roots;
					case 'crater':
						return $author$project$Types$Crater;
					case 'gold':
						return $author$project$Types$Gold;
					case 'advisories':
						return $author$project$Types$AdvisoriesPage;
					case 'builder':
						return $author$project$Types$BuilderRoute(
							$author$project$Main$parseBuilderPkgs(raw));
					case 'toolchains':
						return $author$project$Types$Toolchains;
					case 'log':
						return $author$project$Types$TransparencyLog;
					case 'quickstart':
						return $author$project$Types$QuickStart;
					case 'docs':
						return $author$project$Types$QuickStart;
					case 'login':
						return $author$project$Types$Account;
					case 'register':
						return $author$project$Types$Account;
					case 'tokens':
						return $author$project$Types$Account;
					case 'account':
						return $author$project$Types$Account;
					default:
						break _v0$21;
				}
			} else {
				if (!cleaned.b.b.b) {
					switch (cleaned.a) {
						case 'advisories':
							var _v1 = cleaned.b;
							return $author$project$Types$AdvisoriesPage;
						case 'seeds':
							var _v2 = cleaned.b;
							var name = _v2.a;
							return $author$project$Types$SeedDetail(name);
						case 'seed':
							var _v3 = cleaned.b;
							var name = _v3.a;
							return $author$project$Types$SeedDetail(name);
						default:
							break _v0$21;
					}
				} else {
					break _v0$21;
				}
			}
		}
	}
	return $author$project$Types$Home;
};
var $author$project$Main$currentTab = function (url) {
	var _v0 = $author$project$Main$parseRoute(url);
	if (_v0.$ === 6) {
		var pairs = $author$project$Main$parseQueryPairs(
			$author$project$Main$extractQuery(url));
		var _v1 = A2($author$project$Main$paramValue, pairs, 'tab');
		switch (_v1) {
			case 'proofs':
				return 1;
			case 'benchmarks':
				return 2;
			case 'deps':
				return 3;
			case 'versions':
				return 4;
			case 'readme':
				return 0;
			default:
				var toV = A2($author$project$Main$paramValue, pairs, 'to');
				var fromV = A2($author$project$Main$paramValue, pairs, 'from');
				return ((!$elm$core$String$isEmpty(fromV)) && (!$elm$core$String$isEmpty(toV))) ? 4 : 0;
		}
	} else {
		return 0;
	}
};
var $author$project$Types$AuthLogin = 0;
var $author$project$Types$DiffIdle = {$: 0};
var $author$project$Types$NotAsked = {$: 0};
var $author$project$Main$builderSelectedFor = function (route) {
	if (route.$ === 14) {
		var pkgs = route.a;
		return $author$project$Main$uniqueKeepOrder(pkgs);
	} else {
		return _List_Nil;
	}
};
var $author$project$Types$DetailLoading = {$: 1};
var $author$project$Types$NotRequested = {$: 0};
var $author$project$Main$detailFor = function (route) {
	if (route.$ === 6) {
		return $author$project$Types$DetailLoading;
	} else {
		return $author$project$Types$NotRequested;
	}
};
var $author$project$Types$Health = F9(
	function (status, total_seeds, total_code_seeds, total_programs, total_roots, verified_seeds, verified_together_seeds, total_downloads, toolchains) {
		return {eS: status, aU: toolchains, e9: total_code_seeds, fa: total_downloads, fc: total_programs, fe: total_roots, fg: total_seeds, fA: verified_seeds, fB: verified_together_seeds};
	});
var $author$project$Main$placeholderHealth = A9($author$project$Types$Health, 'ok', 0, 0, 0, 0, 0, 0, 0, 0);
var $author$project$Main$emptyData = function (route) {
	return {
		aB: $author$project$Types$NotAsked,
		ap: _List_Nil,
		aq: _List_Nil,
		ar: false,
		aC: '',
		ab: $elm$core$Maybe$Nothing,
		ac: '',
		aD: 0,
		as: '',
		aE: false,
		aZ: '',
		J: false,
		cs: _List_Nil,
		ad: '',
		ct: _List_Nil,
		at: false,
		s: $author$project$Main$builderSelectedFor(route),
		a1: 'maraca',
		a2: $elm$core$Maybe$Nothing,
		a3: $elm$core$Maybe$Nothing,
		a4: 'All',
		a5: '',
		au: $elm$core$Maybe$Nothing,
		av: $elm$core$Maybe$Nothing,
		F: 0,
		t: '',
		u: '',
		bd: $elm$core$Maybe$Nothing,
		be: 'All',
		bi: $author$project$Main$placeholderHealth,
		o: $elm$core$Maybe$Nothing,
		bp: $elm$core$Maybe$Nothing,
		af: '',
		e: '',
		bD: $elm$core$Maybe$Nothing,
		j: route,
		ah: _List_Nil,
		ai: _List_Nil,
		N: $author$project$Main$detailFor(route),
		aj: $elm$core$Maybe$Nothing,
		A: 0,
		ak: $elm$core$Maybe$Nothing,
		az: _List_Nil,
		bK: 0,
		q: $elm$core$Maybe$Nothing,
		aA: false,
		r: 0,
		y: false,
		l: $elm$core$Maybe$Nothing,
		aU: _List_Nil,
		bX: $elm$core$Maybe$Nothing,
		h: false,
		C: $author$project$Types$DiffIdle,
		aV: false
	};
};
var $elm$url$Url$Builder$toQueryPair = function (_v0) {
	var key = _v0.a;
	var value = _v0.b;
	return key + ('=' + value);
};
var $elm$url$Url$Builder$toQuery = function (parameters) {
	if (!parameters.b) {
		return '';
	} else {
		return '?' + A2(
			$elm$core$String$join,
			'&',
			A2($elm$core$List$map, $elm$url$Url$Builder$toQueryPair, parameters));
	}
};
var $elm$url$Url$Builder$absolute = F2(
	function (pathSegments, parameters) {
		return '/' + (A2($elm$core$String$join, '/', pathSegments) + $elm$url$Url$Builder$toQuery(parameters));
	});
var $author$project$Api$apiUrl = F2(
	function (path, query) {
		return A2(
			$elm$url$Url$Builder$absolute,
			A2(
				$elm$core$List$cons,
				'api',
				A2($elm$core$List$cons, 'v1', path)),
			query);
	});
var $author$project$Types$BenchmarkLeaderboard = F5(
	function (total_runs, benchmarked_seeds, head_to_head_seeds, faster_or_par_seeds, entries) {
		return {co: benchmarked_seeds, aG: entries, dj: faster_or_par_seeds, dz: head_to_head_seeds, ff: total_runs};
	});
var $author$project$Types$andMap = $elm$json$Json$Decode$map2($elm$core$Basics$apR);
var $author$project$Types$BenchmarkLeaderboardItem = function (seed_name) {
	return function (seed_version) {
		return function (description) {
			return function (kind) {
				return function (proof_tier) {
					return function (proof_tier_label) {
						return function (proved) {
							return function (_function) {
								return function (label) {
									return function (ns_per_op) {
										return function (throughput_mb_s) {
											return function (baseline_name) {
												return function (baseline_ns_per_op) {
													return function (speedup_x) {
														return function (benchmarked_fns) {
															return function (hardware_cpu) {
																return function (hardware_arch) {
																	return function (submitted_by) {
																		return function (created_at) {
																			return {aX: baseline_name, aY: baseline_ns_per_op, cn: benchmarked_fns, P: created_at, aw: description, bb: _function, bf: hardware_arch, bg: hardware_cpu, ax: kind, bn: label, bt: ns_per_op, V: proof_tier, ag: proof_tier_label, ay: proved, aP: seed_name, bJ: seed_version, bN: speedup_x, bO: submitted_by, bU: throughput_mb_s};
																		};
																	};
																};
															};
														};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $elm$json$Json$Decode$field = _Json_decodeField;
var $elm$json$Json$Decode$float = _Json_decodeFloat;
var $elm$json$Json$Decode$int = _Json_decodeInt;
var $elm$json$Json$Decode$null = _Json_decodeNull;
var $elm$json$Json$Decode$oneOf = _Json_oneOf;
var $elm$json$Json$Decode$nullable = function (decoder) {
	return $elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				$elm$json$Json$Decode$null($elm$core$Maybe$Nothing),
				A2($elm$json$Json$Decode$map, $elm$core$Maybe$Just, decoder)
			]));
};
var $elm$json$Json$Decode$string = _Json_decodeString;
var $author$project$Types$benchmarkLeaderboardItemDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'created_at', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$succeed('')
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'submitted_by', $elm$json$Json$Decode$string),
					$elm$json$Json$Decode$succeed('')
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'hardware_arch', $elm$json$Json$Decode$string),
						$elm$json$Json$Decode$succeed('')
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2($elm$json$Json$Decode$field, 'hardware_cpu', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed('')
						])),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2($elm$json$Json$Decode$field, 'benchmarked_fns', $elm$json$Json$Decode$int),
								$elm$json$Json$Decode$succeed(1)
							])),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2(
									$elm$json$Json$Decode$field,
									'speedup_x',
									$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
									$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
								])),
						A2(
							$author$project$Types$andMap,
							$elm$json$Json$Decode$oneOf(
								_List_fromArray(
									[
										A2(
										$elm$json$Json$Decode$field,
										'baseline_ns_per_op',
										$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
										$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
									])),
							A2(
								$author$project$Types$andMap,
								$elm$json$Json$Decode$oneOf(
									_List_fromArray(
										[
											A2($elm$json$Json$Decode$field, 'baseline_name', $elm$json$Json$Decode$string),
											$elm$json$Json$Decode$succeed('')
										])),
								A2(
									$author$project$Types$andMap,
									$elm$json$Json$Decode$oneOf(
										_List_fromArray(
											[
												A2(
												$elm$json$Json$Decode$field,
												'throughput_mb_s',
												$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
												$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
											])),
									A2(
										$author$project$Types$andMap,
										A2($elm$json$Json$Decode$field, 'ns_per_op', $elm$json$Json$Decode$float),
										A2(
											$author$project$Types$andMap,
											$elm$json$Json$Decode$oneOf(
												_List_fromArray(
													[
														A2($elm$json$Json$Decode$field, 'label', $elm$json$Json$Decode$string),
														$elm$json$Json$Decode$succeed('')
													])),
											A2(
												$author$project$Types$andMap,
												A2($elm$json$Json$Decode$field, 'function', $elm$json$Json$Decode$string),
												A2(
													$author$project$Types$andMap,
													$elm$json$Json$Decode$oneOf(
														_List_fromArray(
															[
																A2($elm$json$Json$Decode$field, 'proved', $elm$json$Json$Decode$bool),
																$elm$json$Json$Decode$succeed(false)
															])),
													A2(
														$author$project$Types$andMap,
														$elm$json$Json$Decode$oneOf(
															_List_fromArray(
																[
																	A2($elm$json$Json$Decode$field, 'proof_tier_label', $elm$json$Json$Decode$string),
																	$elm$json$Json$Decode$succeed('')
																])),
														A2(
															$author$project$Types$andMap,
															$elm$json$Json$Decode$oneOf(
																_List_fromArray(
																	[
																		A2($elm$json$Json$Decode$field, 'proof_tier', $elm$json$Json$Decode$string),
																		$elm$json$Json$Decode$succeed('')
																	])),
															A2(
																$author$project$Types$andMap,
																$elm$json$Json$Decode$oneOf(
																	_List_fromArray(
																		[
																			A2($elm$json$Json$Decode$field, 'kind', $elm$json$Json$Decode$string),
																			$elm$json$Json$Decode$succeed('lib')
																		])),
																A2(
																	$author$project$Types$andMap,
																	$elm$json$Json$Decode$oneOf(
																		_List_fromArray(
																			[
																				A2($elm$json$Json$Decode$field, 'description', $elm$json$Json$Decode$string),
																				$elm$json$Json$Decode$succeed('')
																			])),
																	A2(
																		$author$project$Types$andMap,
																		A2($elm$json$Json$Decode$field, 'seed_version', $elm$json$Json$Decode$string),
																		A2(
																			$author$project$Types$andMap,
																			A2($elm$json$Json$Decode$field, 'seed_name', $elm$json$Json$Decode$string),
																			$elm$json$Json$Decode$succeed($author$project$Types$BenchmarkLeaderboardItem))))))))))))))))))));
var $elm$json$Json$Decode$list = _Json_decodeList;
var $author$project$Types$benchmarkLeaderboardDecoder = A2(
	$author$project$Types$andMap,
	A2(
		$elm$json$Json$Decode$field,
		'entries',
		$elm$json$Json$Decode$list($author$project$Types$benchmarkLeaderboardItemDecoder)),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'faster_or_par_seeds', $elm$json$Json$Decode$int),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'head_to_head_seeds', $elm$json$Json$Decode$int),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'benchmarked_seeds', $elm$json$Json$Decode$int),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'total_runs', $elm$json$Json$Decode$int),
					$elm$json$Json$Decode$succeed($author$project$Types$BenchmarkLeaderboard))))));
var $elm$json$Json$Decode$decodeString = _Json_runOnString;
var $elm$http$Http$BadStatus_ = F2(
	function (a, b) {
		return {$: 3, a: a, b: b};
	});
var $elm$http$Http$BadUrl_ = function (a) {
	return {$: 0, a: a};
};
var $elm$http$Http$GoodStatus_ = F2(
	function (a, b) {
		return {$: 4, a: a, b: b};
	});
var $elm$http$Http$NetworkError_ = {$: 2};
var $elm$http$Http$Receiving = function (a) {
	return {$: 1, a: a};
};
var $elm$http$Http$Sending = function (a) {
	return {$: 0, a: a};
};
var $elm$http$Http$Timeout_ = {$: 1};
var $elm$core$Dict$RBEmpty_elm_builtin = {$: -2};
var $elm$core$Dict$empty = $elm$core$Dict$RBEmpty_elm_builtin;
var $elm$core$Maybe$isJust = function (maybe) {
	if (!maybe.$) {
		return true;
	} else {
		return false;
	}
};
var $elm$core$Platform$sendToSelf = _Platform_sendToSelf;
var $elm$core$Basics$compare = _Utils_compare;
var $elm$core$Dict$get = F2(
	function (targetKey, dict) {
		get:
		while (true) {
			if (dict.$ === -2) {
				return $elm$core$Maybe$Nothing;
			} else {
				var key = dict.b;
				var value = dict.c;
				var left = dict.d;
				var right = dict.e;
				var _v1 = A2($elm$core$Basics$compare, targetKey, key);
				switch (_v1) {
					case 0:
						var $temp$targetKey = targetKey,
							$temp$dict = left;
						targetKey = $temp$targetKey;
						dict = $temp$dict;
						continue get;
					case 1:
						return $elm$core$Maybe$Just(value);
					default:
						var $temp$targetKey = targetKey,
							$temp$dict = right;
						targetKey = $temp$targetKey;
						dict = $temp$dict;
						continue get;
				}
			}
		}
	});
var $elm$core$Dict$Black = 1;
var $elm$core$Dict$RBNode_elm_builtin = F5(
	function (a, b, c, d, e) {
		return {$: -1, a: a, b: b, c: c, d: d, e: e};
	});
var $elm$core$Dict$Red = 0;
var $elm$core$Dict$balance = F5(
	function (color, key, value, left, right) {
		if ((right.$ === -1) && (!right.a)) {
			var _v1 = right.a;
			var rK = right.b;
			var rV = right.c;
			var rLeft = right.d;
			var rRight = right.e;
			if ((left.$ === -1) && (!left.a)) {
				var _v3 = left.a;
				var lK = left.b;
				var lV = left.c;
				var lLeft = left.d;
				var lRight = left.e;
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					0,
					key,
					value,
					A5($elm$core$Dict$RBNode_elm_builtin, 1, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 1, rK, rV, rLeft, rRight));
			} else {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					color,
					rK,
					rV,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, key, value, left, rLeft),
					rRight);
			}
		} else {
			if ((((left.$ === -1) && (!left.a)) && (left.d.$ === -1)) && (!left.d.a)) {
				var _v5 = left.a;
				var lK = left.b;
				var lV = left.c;
				var _v6 = left.d;
				var _v7 = _v6.a;
				var llK = _v6.b;
				var llV = _v6.c;
				var llLeft = _v6.d;
				var llRight = _v6.e;
				var lRight = left.e;
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					0,
					lK,
					lV,
					A5($elm$core$Dict$RBNode_elm_builtin, 1, llK, llV, llLeft, llRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 1, key, value, lRight, right));
			} else {
				return A5($elm$core$Dict$RBNode_elm_builtin, color, key, value, left, right);
			}
		}
	});
var $elm$core$Dict$insertHelp = F3(
	function (key, value, dict) {
		if (dict.$ === -2) {
			return A5($elm$core$Dict$RBNode_elm_builtin, 0, key, value, $elm$core$Dict$RBEmpty_elm_builtin, $elm$core$Dict$RBEmpty_elm_builtin);
		} else {
			var nColor = dict.a;
			var nKey = dict.b;
			var nValue = dict.c;
			var nLeft = dict.d;
			var nRight = dict.e;
			var _v1 = A2($elm$core$Basics$compare, key, nKey);
			switch (_v1) {
				case 0:
					return A5(
						$elm$core$Dict$balance,
						nColor,
						nKey,
						nValue,
						A3($elm$core$Dict$insertHelp, key, value, nLeft),
						nRight);
				case 1:
					return A5($elm$core$Dict$RBNode_elm_builtin, nColor, nKey, value, nLeft, nRight);
				default:
					return A5(
						$elm$core$Dict$balance,
						nColor,
						nKey,
						nValue,
						nLeft,
						A3($elm$core$Dict$insertHelp, key, value, nRight));
			}
		}
	});
var $elm$core$Dict$insert = F3(
	function (key, value, dict) {
		var _v0 = A3($elm$core$Dict$insertHelp, key, value, dict);
		if ((_v0.$ === -1) && (!_v0.a)) {
			var _v1 = _v0.a;
			var k = _v0.b;
			var v = _v0.c;
			var l = _v0.d;
			var r = _v0.e;
			return A5($elm$core$Dict$RBNode_elm_builtin, 1, k, v, l, r);
		} else {
			var x = _v0;
			return x;
		}
	});
var $elm$core$Dict$getMin = function (dict) {
	getMin:
	while (true) {
		if ((dict.$ === -1) && (dict.d.$ === -1)) {
			var left = dict.d;
			var $temp$dict = left;
			dict = $temp$dict;
			continue getMin;
		} else {
			return dict;
		}
	}
};
var $elm$core$Dict$moveRedLeft = function (dict) {
	if (((dict.$ === -1) && (dict.d.$ === -1)) && (dict.e.$ === -1)) {
		if ((dict.e.d.$ === -1) && (!dict.e.d.a)) {
			var clr = dict.a;
			var k = dict.b;
			var v = dict.c;
			var _v1 = dict.d;
			var lClr = _v1.a;
			var lK = _v1.b;
			var lV = _v1.c;
			var lLeft = _v1.d;
			var lRight = _v1.e;
			var _v2 = dict.e;
			var rClr = _v2.a;
			var rK = _v2.b;
			var rV = _v2.c;
			var rLeft = _v2.d;
			var _v3 = rLeft.a;
			var rlK = rLeft.b;
			var rlV = rLeft.c;
			var rlL = rLeft.d;
			var rlR = rLeft.e;
			var rRight = _v2.e;
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				0,
				rlK,
				rlV,
				A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					rlL),
				A5($elm$core$Dict$RBNode_elm_builtin, 1, rK, rV, rlR, rRight));
		} else {
			var clr = dict.a;
			var k = dict.b;
			var v = dict.c;
			var _v4 = dict.d;
			var lClr = _v4.a;
			var lK = _v4.b;
			var lV = _v4.c;
			var lLeft = _v4.d;
			var lRight = _v4.e;
			var _v5 = dict.e;
			var rClr = _v5.a;
			var rK = _v5.b;
			var rV = _v5.c;
			var rLeft = _v5.d;
			var rRight = _v5.e;
			if (clr === 1) {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight));
			} else {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight));
			}
		}
	} else {
		return dict;
	}
};
var $elm$core$Dict$moveRedRight = function (dict) {
	if (((dict.$ === -1) && (dict.d.$ === -1)) && (dict.e.$ === -1)) {
		if ((dict.d.d.$ === -1) && (!dict.d.d.a)) {
			var clr = dict.a;
			var k = dict.b;
			var v = dict.c;
			var _v1 = dict.d;
			var lClr = _v1.a;
			var lK = _v1.b;
			var lV = _v1.c;
			var _v2 = _v1.d;
			var _v3 = _v2.a;
			var llK = _v2.b;
			var llV = _v2.c;
			var llLeft = _v2.d;
			var llRight = _v2.e;
			var lRight = _v1.e;
			var _v4 = dict.e;
			var rClr = _v4.a;
			var rK = _v4.b;
			var rV = _v4.c;
			var rLeft = _v4.d;
			var rRight = _v4.e;
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				0,
				lK,
				lV,
				A5($elm$core$Dict$RBNode_elm_builtin, 1, llK, llV, llLeft, llRight),
				A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					lRight,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight)));
		} else {
			var clr = dict.a;
			var k = dict.b;
			var v = dict.c;
			var _v5 = dict.d;
			var lClr = _v5.a;
			var lK = _v5.b;
			var lV = _v5.c;
			var lLeft = _v5.d;
			var lRight = _v5.e;
			var _v6 = dict.e;
			var rClr = _v6.a;
			var rK = _v6.b;
			var rV = _v6.c;
			var rLeft = _v6.d;
			var rRight = _v6.e;
			if (clr === 1) {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight));
			} else {
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					1,
					k,
					v,
					A5($elm$core$Dict$RBNode_elm_builtin, 0, lK, lV, lLeft, lRight),
					A5($elm$core$Dict$RBNode_elm_builtin, 0, rK, rV, rLeft, rRight));
			}
		}
	} else {
		return dict;
	}
};
var $elm$core$Dict$removeHelpPrepEQGT = F7(
	function (targetKey, dict, color, key, value, left, right) {
		if ((left.$ === -1) && (!left.a)) {
			var _v1 = left.a;
			var lK = left.b;
			var lV = left.c;
			var lLeft = left.d;
			var lRight = left.e;
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				color,
				lK,
				lV,
				lLeft,
				A5($elm$core$Dict$RBNode_elm_builtin, 0, key, value, lRight, right));
		} else {
			_v2$2:
			while (true) {
				if ((right.$ === -1) && (right.a === 1)) {
					if (right.d.$ === -1) {
						if (right.d.a === 1) {
							var _v3 = right.a;
							var _v4 = right.d;
							var _v5 = _v4.a;
							return $elm$core$Dict$moveRedRight(dict);
						} else {
							break _v2$2;
						}
					} else {
						var _v6 = right.a;
						var _v7 = right.d;
						return $elm$core$Dict$moveRedRight(dict);
					}
				} else {
					break _v2$2;
				}
			}
			return dict;
		}
	});
var $elm$core$Dict$removeMin = function (dict) {
	if ((dict.$ === -1) && (dict.d.$ === -1)) {
		var color = dict.a;
		var key = dict.b;
		var value = dict.c;
		var left = dict.d;
		var lColor = left.a;
		var lLeft = left.d;
		var right = dict.e;
		if (lColor === 1) {
			if ((lLeft.$ === -1) && (!lLeft.a)) {
				var _v3 = lLeft.a;
				return A5(
					$elm$core$Dict$RBNode_elm_builtin,
					color,
					key,
					value,
					$elm$core$Dict$removeMin(left),
					right);
			} else {
				var _v4 = $elm$core$Dict$moveRedLeft(dict);
				if (_v4.$ === -1) {
					var nColor = _v4.a;
					var nKey = _v4.b;
					var nValue = _v4.c;
					var nLeft = _v4.d;
					var nRight = _v4.e;
					return A5(
						$elm$core$Dict$balance,
						nColor,
						nKey,
						nValue,
						$elm$core$Dict$removeMin(nLeft),
						nRight);
				} else {
					return $elm$core$Dict$RBEmpty_elm_builtin;
				}
			}
		} else {
			return A5(
				$elm$core$Dict$RBNode_elm_builtin,
				color,
				key,
				value,
				$elm$core$Dict$removeMin(left),
				right);
		}
	} else {
		return $elm$core$Dict$RBEmpty_elm_builtin;
	}
};
var $elm$core$Dict$removeHelp = F2(
	function (targetKey, dict) {
		if (dict.$ === -2) {
			return $elm$core$Dict$RBEmpty_elm_builtin;
		} else {
			var color = dict.a;
			var key = dict.b;
			var value = dict.c;
			var left = dict.d;
			var right = dict.e;
			if (_Utils_cmp(targetKey, key) < 0) {
				if ((left.$ === -1) && (left.a === 1)) {
					var _v4 = left.a;
					var lLeft = left.d;
					if ((lLeft.$ === -1) && (!lLeft.a)) {
						var _v6 = lLeft.a;
						return A5(
							$elm$core$Dict$RBNode_elm_builtin,
							color,
							key,
							value,
							A2($elm$core$Dict$removeHelp, targetKey, left),
							right);
					} else {
						var _v7 = $elm$core$Dict$moveRedLeft(dict);
						if (_v7.$ === -1) {
							var nColor = _v7.a;
							var nKey = _v7.b;
							var nValue = _v7.c;
							var nLeft = _v7.d;
							var nRight = _v7.e;
							return A5(
								$elm$core$Dict$balance,
								nColor,
								nKey,
								nValue,
								A2($elm$core$Dict$removeHelp, targetKey, nLeft),
								nRight);
						} else {
							return $elm$core$Dict$RBEmpty_elm_builtin;
						}
					}
				} else {
					return A5(
						$elm$core$Dict$RBNode_elm_builtin,
						color,
						key,
						value,
						A2($elm$core$Dict$removeHelp, targetKey, left),
						right);
				}
			} else {
				return A2(
					$elm$core$Dict$removeHelpEQGT,
					targetKey,
					A7($elm$core$Dict$removeHelpPrepEQGT, targetKey, dict, color, key, value, left, right));
			}
		}
	});
var $elm$core$Dict$removeHelpEQGT = F2(
	function (targetKey, dict) {
		if (dict.$ === -1) {
			var color = dict.a;
			var key = dict.b;
			var value = dict.c;
			var left = dict.d;
			var right = dict.e;
			if (_Utils_eq(targetKey, key)) {
				var _v1 = $elm$core$Dict$getMin(right);
				if (_v1.$ === -1) {
					var minKey = _v1.b;
					var minValue = _v1.c;
					return A5(
						$elm$core$Dict$balance,
						color,
						minKey,
						minValue,
						left,
						$elm$core$Dict$removeMin(right));
				} else {
					return $elm$core$Dict$RBEmpty_elm_builtin;
				}
			} else {
				return A5(
					$elm$core$Dict$balance,
					color,
					key,
					value,
					left,
					A2($elm$core$Dict$removeHelp, targetKey, right));
			}
		} else {
			return $elm$core$Dict$RBEmpty_elm_builtin;
		}
	});
var $elm$core$Dict$remove = F2(
	function (key, dict) {
		var _v0 = A2($elm$core$Dict$removeHelp, key, dict);
		if ((_v0.$ === -1) && (!_v0.a)) {
			var _v1 = _v0.a;
			var k = _v0.b;
			var v = _v0.c;
			var l = _v0.d;
			var r = _v0.e;
			return A5($elm$core$Dict$RBNode_elm_builtin, 1, k, v, l, r);
		} else {
			var x = _v0;
			return x;
		}
	});
var $elm$core$Dict$update = F3(
	function (targetKey, alter, dictionary) {
		var _v0 = alter(
			A2($elm$core$Dict$get, targetKey, dictionary));
		if (!_v0.$) {
			var value = _v0.a;
			return A3($elm$core$Dict$insert, targetKey, value, dictionary);
		} else {
			return A2($elm$core$Dict$remove, targetKey, dictionary);
		}
	});
var $elm$core$Basics$composeR = F3(
	function (f, g, x) {
		return g(
			f(x));
	});
var $elm$http$Http$expectStringResponse = F2(
	function (toMsg, toResult) {
		return A3(
			_Http_expect,
			'',
			$elm$core$Basics$identity,
			A2($elm$core$Basics$composeR, toResult, toMsg));
	});
var $elm$core$Result$mapError = F2(
	function (f, result) {
		if (!result.$) {
			var v = result.a;
			return $elm$core$Result$Ok(v);
		} else {
			var e = result.a;
			return $elm$core$Result$Err(
				f(e));
		}
	});
var $elm$http$Http$BadBody = function (a) {
	return {$: 4, a: a};
};
var $elm$http$Http$BadStatus = function (a) {
	return {$: 3, a: a};
};
var $elm$http$Http$BadUrl = function (a) {
	return {$: 0, a: a};
};
var $elm$http$Http$NetworkError = {$: 2};
var $elm$http$Http$Timeout = {$: 1};
var $elm$http$Http$resolve = F2(
	function (toResult, response) {
		switch (response.$) {
			case 0:
				var url = response.a;
				return $elm$core$Result$Err(
					$elm$http$Http$BadUrl(url));
			case 1:
				return $elm$core$Result$Err($elm$http$Http$Timeout);
			case 2:
				return $elm$core$Result$Err($elm$http$Http$NetworkError);
			case 3:
				var metadata = response.a;
				return $elm$core$Result$Err(
					$elm$http$Http$BadStatus(metadata.eT));
			default:
				var body = response.b;
				return A2(
					$elm$core$Result$mapError,
					$elm$http$Http$BadBody,
					toResult(body));
		}
	});
var $elm$http$Http$expectJson = F2(
	function (toMsg, decoder) {
		return A2(
			$elm$http$Http$expectStringResponse,
			toMsg,
			$elm$http$Http$resolve(
				function (string) {
					return A2(
						$elm$core$Result$mapError,
						$elm$json$Json$Decode$errorToString,
						A2($elm$json$Json$Decode$decodeString, decoder, string));
				}));
	});
var $elm$http$Http$emptyBody = _Http_emptyBody;
var $elm$http$Http$Request = function (a) {
	return {$: 1, a: a};
};
var $elm$http$Http$State = F2(
	function (reqs, subs) {
		return {bE: reqs, bP: subs};
	});
var $elm$http$Http$init = $elm$core$Task$succeed(
	A2($elm$http$Http$State, $elm$core$Dict$empty, _List_Nil));
var $elm$core$Process$kill = _Scheduler_kill;
var $elm$core$Process$spawn = _Scheduler_spawn;
var $elm$http$Http$updateReqs = F3(
	function (router, cmds, reqs) {
		updateReqs:
		while (true) {
			if (!cmds.b) {
				return $elm$core$Task$succeed(reqs);
			} else {
				var cmd = cmds.a;
				var otherCmds = cmds.b;
				if (!cmd.$) {
					var tracker = cmd.a;
					var _v2 = A2($elm$core$Dict$get, tracker, reqs);
					if (_v2.$ === 1) {
						var $temp$router = router,
							$temp$cmds = otherCmds,
							$temp$reqs = reqs;
						router = $temp$router;
						cmds = $temp$cmds;
						reqs = $temp$reqs;
						continue updateReqs;
					} else {
						var pid = _v2.a;
						return A2(
							$elm$core$Task$andThen,
							function (_v3) {
								return A3(
									$elm$http$Http$updateReqs,
									router,
									otherCmds,
									A2($elm$core$Dict$remove, tracker, reqs));
							},
							$elm$core$Process$kill(pid));
					}
				} else {
					var req = cmd.a;
					return A2(
						$elm$core$Task$andThen,
						function (pid) {
							var _v4 = req._;
							if (_v4.$ === 1) {
								return A3($elm$http$Http$updateReqs, router, otherCmds, reqs);
							} else {
								var tracker = _v4.a;
								return A3(
									$elm$http$Http$updateReqs,
									router,
									otherCmds,
									A3($elm$core$Dict$insert, tracker, pid, reqs));
							}
						},
						$elm$core$Process$spawn(
							A3(
								_Http_toTask,
								router,
								$elm$core$Platform$sendToApp(router),
								req)));
				}
			}
		}
	});
var $elm$http$Http$onEffects = F4(
	function (router, cmds, subs, state) {
		return A2(
			$elm$core$Task$andThen,
			function (reqs) {
				return $elm$core$Task$succeed(
					A2($elm$http$Http$State, reqs, subs));
			},
			A3($elm$http$Http$updateReqs, router, cmds, state.bE));
	});
var $elm$http$Http$maybeSend = F4(
	function (router, desiredTracker, progress, _v0) {
		var actualTracker = _v0.a;
		var toMsg = _v0.b;
		return _Utils_eq(desiredTracker, actualTracker) ? $elm$core$Maybe$Just(
			A2(
				$elm$core$Platform$sendToApp,
				router,
				toMsg(progress))) : $elm$core$Maybe$Nothing;
	});
var $elm$http$Http$onSelfMsg = F3(
	function (router, _v0, state) {
		var tracker = _v0.a;
		var progress = _v0.b;
		return A2(
			$elm$core$Task$andThen,
			function (_v1) {
				return $elm$core$Task$succeed(state);
			},
			$elm$core$Task$sequence(
				A2(
					$elm$core$List$filterMap,
					A3($elm$http$Http$maybeSend, router, tracker, progress),
					state.bP)));
	});
var $elm$http$Http$Cancel = function (a) {
	return {$: 0, a: a};
};
var $elm$http$Http$cmdMap = F2(
	function (func, cmd) {
		if (!cmd.$) {
			var tracker = cmd.a;
			return $elm$http$Http$Cancel(tracker);
		} else {
			var r = cmd.a;
			return $elm$http$Http$Request(
				{
					ce: r.ce,
					E: r.E,
					a: A2(_Http_mapExpect, func, r.a),
					S: r.S,
					U: r.U,
					Z: r.Z,
					_: r._,
					b: r.b
				});
		}
	});
var $elm$http$Http$MySub = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$http$Http$subMap = F2(
	function (func, _v0) {
		var tracker = _v0.a;
		var toMsg = _v0.b;
		return A2(
			$elm$http$Http$MySub,
			tracker,
			A2($elm$core$Basics$composeR, toMsg, func));
	});
_Platform_effectManagers['Http'] = _Platform_createManager($elm$http$Http$init, $elm$http$Http$onEffects, $elm$http$Http$onSelfMsg, $elm$http$Http$cmdMap, $elm$http$Http$subMap);
var $elm$http$Http$command = _Platform_leaf('Http');
var $elm$http$Http$subscription = _Platform_leaf('Http');
var $elm$http$Http$request = function (r) {
	return $elm$http$Http$command(
		$elm$http$Http$Request(
			{ce: false, E: r.E, a: r.a, S: r.S, U: r.U, Z: r.Z, _: r._, b: r.b}));
};
var $elm$http$Http$get = function (r) {
	return $elm$http$Http$request(
		{E: $elm$http$Http$emptyBody, a: r.a, S: _List_Nil, U: 'GET', Z: $elm$core$Maybe$Nothing, _: $elm$core$Maybe$Nothing, b: r.b});
};
var $author$project$Api$fetchBenchmarkLeaderboard = function (toMsg) {
	return $elm$http$Http$get(
		{
			a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$benchmarkLeaderboardDecoder),
			b: A2(
				$author$project$Api$apiUrl,
				_List_fromArray(
					['benchmarks', 'leaderboard']),
				_List_Nil)
		});
};
var $author$project$Types$GotSeeds = function (a) {
	return {$: 3, a: a};
};
var $elm$url$Url$Builder$QueryParameter = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$url$Url$percentEncode = _Url_percentEncode;
var $elm$url$Url$Builder$string = F2(
	function (key, value) {
		return A2(
			$elm$url$Url$Builder$QueryParameter,
			$elm$url$Url$percentEncode(key),
			$elm$url$Url$percentEncode(value));
	});
var $author$project$Api$searchQuery = F5(
	function (q, verifiedOnly, keyword, kind, sort) {
		var verParam = verifiedOnly ? _List_fromArray(
			[
				A2($elm$url$Url$Builder$string, 'verified', 'true')
			]) : _List_Nil;
		var sortStr = function () {
			switch (sort) {
				case 0:
					return 'downloads';
				case 1:
					return 'score';
				case 2:
					return 'speed';
				case 3:
					return 'name';
				default:
					return 'updated';
			}
		}();
		var qParam = $elm$core$String$isEmpty(
			$elm$core$String$trim(q)) ? _List_Nil : _List_fromArray(
			[
				A2(
				$elm$url$Url$Builder$string,
				'q',
				$elm$core$String$trim(q))
			]);
		var kwParam = function () {
			if (!keyword.$) {
				var kw = keyword.a;
				return _List_fromArray(
					[
						A2($elm$url$Url$Builder$string, 'keyword', kw)
					]);
			} else {
				return _List_Nil;
			}
		}();
		var kindParam = function () {
			if (!kind.$) {
				var k = kind.a;
				return _List_fromArray(
					[
						A2($elm$url$Url$Builder$string, 'kind', k)
					]);
			} else {
				return _List_Nil;
			}
		}();
		return _Utils_ap(
			qParam,
			_Utils_ap(
				verParam,
				_Utils_ap(
					kwParam,
					_Utils_ap(
						kindParam,
						_List_fromArray(
							[
								A2($elm$url$Url$Builder$string, 'sort', sortStr)
							])))));
	});
var $author$project$Types$SeedSearchResponse = F2(
	function (seeds, total) {
		return {az: seeds, e8: total};
	});
var $author$project$Types$SeedSummary = function (name) {
	return function (latest_version) {
		return function (kind) {
			return function (description) {
				return function (license) {
					return function (repository) {
						return function (keywords) {
							return function (downloads) {
								return function (proved) {
									return function (axioms) {
										return function (proof_holes) {
											return function (tests_passed) {
												return function (updated_at) {
													return function (verified_together) {
														return function (closure_size) {
															return function (transitive_axioms) {
																return function (proof_tier) {
																	return function (proof_tier_label) {
																		return function (best_speedup_x) {
																			return function (best_baseline_name) {
																				return function (best_ns_per_op) {
																					return function (score) {
																						return function (scoreTenths) {
																							return function (grade) {
																								return {aW: axioms, a_: best_baseline_name, a$: best_ns_per_op, a0: best_speedup_x, cD: closure_size, aw: description, Q: downloads, aI: grade, bm: keywords, ax: kind, bo: latest_version, bq: license, bs: name, bB: proof_holes, V: proof_tier, ag: proof_tier_label, ay: proved, aN: repository, W: score, X: scoreTenths, bT: tests_passed, bW: transitive_axioms, bY: updated_at, b$: verified_together};
																							};
																						};
																					};
																				};
																			};
																		};
																	};
																};
															};
														};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$withSummaryTenthsFallback = function (s) {
	return (s.X > 0) ? s : _Utils_update(
		s,
		{
			X: A2($elm$core$Basics$max, 0, s.W * 10)
		});
};
var $author$project$Types$seedSummaryDecoder = A2(
	$elm$json$Json$Decode$map,
	$author$project$Types$withSummaryTenthsFallback,
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'grade', $elm$json$Json$Decode$string),
					$elm$json$Json$Decode$succeed('')
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'score_tenths', $elm$json$Json$Decode$int),
						$elm$json$Json$Decode$succeed(0)
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2($elm$json$Json$Decode$field, 'score', $elm$json$Json$Decode$int),
							$elm$json$Json$Decode$succeed(0)
						])),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2(
								$elm$json$Json$Decode$field,
								'best_ns_per_op',
								$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
								$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
							])),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2(
									$elm$json$Json$Decode$field,
									'best_baseline_name',
									$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
									$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
								])),
						A2(
							$author$project$Types$andMap,
							$elm$json$Json$Decode$oneOf(
								_List_fromArray(
									[
										A2(
										$elm$json$Json$Decode$field,
										'best_speedup_x',
										$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
										$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
									])),
							A2(
								$author$project$Types$andMap,
								$elm$json$Json$Decode$oneOf(
									_List_fromArray(
										[
											A2($elm$json$Json$Decode$field, 'proof_tier_label', $elm$json$Json$Decode$string),
											$elm$json$Json$Decode$succeed('')
										])),
								A2(
									$author$project$Types$andMap,
									$elm$json$Json$Decode$oneOf(
										_List_fromArray(
											[
												A2($elm$json$Json$Decode$field, 'proof_tier', $elm$json$Json$Decode$string),
												$elm$json$Json$Decode$succeed('')
											])),
									A2(
										$author$project$Types$andMap,
										$elm$json$Json$Decode$oneOf(
											_List_fromArray(
												[
													A2($elm$json$Json$Decode$field, 'transitive_axioms', $elm$json$Json$Decode$int),
													A2($elm$json$Json$Decode$field, 'axioms', $elm$json$Json$Decode$int)
												])),
										A2(
											$author$project$Types$andMap,
											$elm$json$Json$Decode$oneOf(
												_List_fromArray(
													[
														A2($elm$json$Json$Decode$field, 'closure_size', $elm$json$Json$Decode$int),
														$elm$json$Json$Decode$succeed(1)
													])),
											A2(
												$author$project$Types$andMap,
												$elm$json$Json$Decode$oneOf(
													_List_fromArray(
														[
															A2($elm$json$Json$Decode$field, 'verified_together', $elm$json$Json$Decode$bool),
															A2($elm$json$Json$Decode$field, 'proved', $elm$json$Json$Decode$bool)
														])),
												A2(
													$author$project$Types$andMap,
													A2($elm$json$Json$Decode$field, 'updated_at', $elm$json$Json$Decode$string),
													A2(
														$author$project$Types$andMap,
														A2($elm$json$Json$Decode$field, 'tests_passed', $elm$json$Json$Decode$int),
														A2(
															$author$project$Types$andMap,
															A2($elm$json$Json$Decode$field, 'proof_holes', $elm$json$Json$Decode$int),
															A2(
																$author$project$Types$andMap,
																A2($elm$json$Json$Decode$field, 'axioms', $elm$json$Json$Decode$int),
																A2(
																	$author$project$Types$andMap,
																	A2($elm$json$Json$Decode$field, 'proved', $elm$json$Json$Decode$bool),
																	A2(
																		$author$project$Types$andMap,
																		A2($elm$json$Json$Decode$field, 'downloads', $elm$json$Json$Decode$int),
																		A2(
																			$author$project$Types$andMap,
																			A2(
																				$elm$json$Json$Decode$field,
																				'keywords',
																				$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
																			A2(
																				$author$project$Types$andMap,
																				A2($elm$json$Json$Decode$field, 'repository', $elm$json$Json$Decode$string),
																				A2(
																					$author$project$Types$andMap,
																					A2($elm$json$Json$Decode$field, 'license', $elm$json$Json$Decode$string),
																					A2(
																						$author$project$Types$andMap,
																						A2($elm$json$Json$Decode$field, 'description', $elm$json$Json$Decode$string),
																						A2(
																							$author$project$Types$andMap,
																							A2($elm$json$Json$Decode$field, 'kind', $elm$json$Json$Decode$string),
																							A2(
																								$author$project$Types$andMap,
																								A2($elm$json$Json$Decode$field, 'latest_version', $elm$json$Json$Decode$string),
																								A2(
																									$author$project$Types$andMap,
																									A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
																									$elm$json$Json$Decode$succeed($author$project$Types$SeedSummary))))))))))))))))))))))))));
var $author$project$Types$seedSearchDecoder = A3(
	$elm$json$Json$Decode$map2,
	$author$project$Types$SeedSearchResponse,
	A2(
		$elm$json$Json$Decode$field,
		'seeds',
		$elm$json$Json$Decode$list($author$project$Types$seedSummaryDecoder)),
	A2($elm$json$Json$Decode$field, 'total', $elm$json$Json$Decode$int));
var $author$project$Api$fetchSeeds = F6(
	function (q, verifiedOnly, keyword, kind, sort, toMsg) {
		return $elm$http$Http$get(
			{
				a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$seedSearchDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['seeds']),
					A5($author$project$Api$searchQuery, q, verifiedOnly, keyword, kind, sort))
			});
	});
var $author$project$Main$kindForRoute = function (route) {
	switch (route.$) {
		case 5:
			return $elm$core$Maybe$Just('root');
		case 4:
			return $elm$core$Maybe$Just('bin');
		case 1:
			return $elm$core$Maybe$Just('lib');
		default:
			return $elm$core$Maybe$Nothing;
	}
};
var $author$project$Main$fetchForRoute = F5(
	function (route, q, verifiedOnly, keyword, sort) {
		return A6(
			$author$project$Api$fetchSeeds,
			q,
			verifiedOnly,
			keyword,
			$author$project$Main$kindForRoute(route),
			sort,
			$author$project$Types$GotSeeds);
	});
var $author$project$Types$healthDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'toolchains', $elm$json$Json$Decode$int),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'total_downloads', $elm$json$Json$Decode$int),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'verified_together_seeds', $elm$json$Json$Decode$int),
						A2($elm$json$Json$Decode$field, 'verified_seeds', $elm$json$Json$Decode$int)
					])),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'verified_seeds', $elm$json$Json$Decode$int),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2($elm$json$Json$Decode$field, 'total_roots', $elm$json$Json$Decode$int),
								$elm$json$Json$Decode$succeed(0)
							])),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2($elm$json$Json$Decode$field, 'total_programs', $elm$json$Json$Decode$int),
									$elm$json$Json$Decode$succeed(0)
								])),
						A2(
							$author$project$Types$andMap,
							$elm$json$Json$Decode$oneOf(
								_List_fromArray(
									[
										A2($elm$json$Json$Decode$field, 'total_code_seeds', $elm$json$Json$Decode$int),
										A2($elm$json$Json$Decode$field, 'total_seeds', $elm$json$Json$Decode$int)
									])),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'total_seeds', $elm$json$Json$Decode$int),
								A2(
									$author$project$Types$andMap,
									A2($elm$json$Json$Decode$field, 'status', $elm$json$Json$Decode$string),
									$elm$json$Json$Decode$succeed($author$project$Types$Health))))))))));
var $author$project$Api$fetchHealth = function (toMsg) {
	return $elm$http$Http$get(
		{
			a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$healthDecoder),
			b: A2(
				$author$project$Api$apiUrl,
				_List_fromArray(
					['health']),
				_List_Nil)
		});
};
var $elm$http$Http$Header = F2(
	function (a, b) {
		return {$: 0, a: a, b: b};
	});
var $elm$http$Http$header = $elm$http$Http$Header;
var $author$project$Api$authHeader = function (token) {
	return A2($elm$http$Http$header, 'Authorization', 'Bearer ' + token);
};
var $author$project$Api$expectJsonWithError = F2(
	function (toMsg, decoder) {
		return A2(
			$elm$http$Http$expectStringResponse,
			toMsg,
			function (response) {
				switch (response.$) {
					case 0:
						var url = response.a;
						return $elm$core$Result$Err('Bad URL: ' + url);
					case 1:
						return $elm$core$Result$Err('Request timed out.');
					case 2:
						return $elm$core$Result$Err('Network error. Please try again.');
					case 3:
						var meta = response.a;
						var body = response.b;
						var _v1 = A2(
							$elm$json$Json$Decode$decodeString,
							A2($elm$json$Json$Decode$field, 'error', $elm$json$Json$Decode$string),
							body);
						if (!_v1.$) {
							var msg = _v1.a;
							return $elm$core$Result$Err(msg);
						} else {
							return $elm$core$Result$Err(
								'Request failed (HTTP ' + ($elm$core$String$fromInt(meta.eT) + ').'));
						}
					default:
						var body = response.b;
						var _v2 = A2($elm$json$Json$Decode$decodeString, decoder, body);
						if (!_v2.$) {
							var val = _v2.a;
							return $elm$core$Result$Ok(val);
						} else {
							var e = _v2.a;
							return $elm$core$Result$Err(
								'Invalid response: ' + $elm$json$Json$Decode$errorToString(e));
						}
				}
			});
	});
var $author$project$Types$UserProfile = F7(
	function (id, username, email, is_admin, created_at, seeds, active_tokens) {
		return {b8: active_tokens, P: created_at, a7: email, T: id, bk: is_admin, az: seeds, bZ: username};
	});
var $author$project$Types$userProfileDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'active_tokens', $elm$json$Json$Decode$int),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'seeds',
			$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'created_at', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'is_admin', $elm$json$Json$Decode$bool),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'email', $elm$json$Json$Decode$string),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'username', $elm$json$Json$Decode$string),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'id', $elm$json$Json$Decode$int),
							$elm$json$Json$Decode$succeed($author$project$Types$UserProfile))))))));
var $author$project$Api$fetchMe = F2(
	function (sessionToken, toMsg) {
		return $elm$http$Http$request(
			{
				E: $elm$http$Http$emptyBody,
				a: A2($author$project$Api$expectJsonWithError, toMsg, $author$project$Types$userProfileDecoder),
				S: _List_fromArray(
					[
						$author$project$Api$authHeader(sessionToken)
					]),
				U: 'GET',
				Z: $elm$core$Maybe$Nothing,
				_: $elm$core$Maybe$Nothing,
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['me']),
					_List_Nil)
			});
	});
var $author$project$Types$ApiTokenInfo = F7(
	function (id, name, token_prefix, scope, created_at, last_used_at, revoked_at) {
		return {P: created_at, T: id, dF: last_used_at, bs: name, ew: revoked_at, bI: scope, bV: token_prefix};
	});
var $author$project$Types$apiTokenInfoDecoder = A2(
	$author$project$Types$andMap,
	A2(
		$elm$json$Json$Decode$field,
		'revoked_at',
		$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'last_used_at',
			$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'created_at', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'scope', $elm$json$Json$Decode$string),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'token_prefix', $elm$json$Json$Decode$string),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'id', $elm$json$Json$Decode$int),
							$elm$json$Json$Decode$succeed($author$project$Types$ApiTokenInfo))))))));
var $author$project$Api$fetchTokens = F2(
	function (sessionToken, toMsg) {
		return $elm$http$Http$request(
			{
				E: $elm$http$Http$emptyBody,
				a: A2(
					$author$project$Api$expectJsonWithError,
					toMsg,
					A2(
						$elm$json$Json$Decode$field,
						'tokens',
						$elm$json$Json$Decode$list($author$project$Types$apiTokenInfoDecoder))),
				S: _List_fromArray(
					[
						$author$project$Api$authHeader(sessionToken)
					]),
				U: 'GET',
				Z: $elm$core$Maybe$Nothing,
				_: $elm$core$Maybe$Nothing,
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['tokens']),
					_List_Nil)
			});
	});
var $author$project$Types$ToolchainResponse = function (toolchains) {
	return {aU: toolchains};
};
var $author$project$Types$Toolchain = function (version) {
	return function (target) {
		return function (rattle_sha256) {
			return function (antt_sha256) {
				return function (archive_sha256) {
					return function (size_bytes) {
						return function (downloads) {
							return function (published_at) {
								return function (download_url) {
									return function (external_url) {
										return function (build_mode) {
											return function (source_repo) {
												return function (credit) {
													return function (caveat) {
														return {ci: antt_sha256, cj: archive_sha256, cr: build_mode, cx: caveat, cT: credit, c1: download_url, Q: downloads, dh: external_url, aM: published_at, eh: rattle_sha256, bM: size_bytes, eM: source_repo, bS: target, b0: version};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$toolchainDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'caveat', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$succeed('')
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'credit', $elm$json$Json$Decode$string),
					$elm$json$Json$Decode$succeed('')
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'source_repo', $elm$json$Json$Decode$string),
						$elm$json$Json$Decode$succeed('')
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2($elm$json$Json$Decode$field, 'build_mode', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed('prebuilt')
						])),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2($elm$json$Json$Decode$field, 'external_url', $elm$json$Json$Decode$string),
								$elm$json$Json$Decode$succeed('')
							])),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'download_url', $elm$json$Json$Decode$string),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'published_at', $elm$json$Json$Decode$string),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'downloads', $elm$json$Json$Decode$int),
								A2(
									$author$project$Types$andMap,
									A2($elm$json$Json$Decode$field, 'size_bytes', $elm$json$Json$Decode$int),
									A2(
										$author$project$Types$andMap,
										A2($elm$json$Json$Decode$field, 'archive_sha256', $elm$json$Json$Decode$string),
										A2(
											$author$project$Types$andMap,
											A2($elm$json$Json$Decode$field, 'antt_sha256', $elm$json$Json$Decode$string),
											A2(
												$author$project$Types$andMap,
												A2($elm$json$Json$Decode$field, 'rattle_sha256', $elm$json$Json$Decode$string),
												A2(
													$author$project$Types$andMap,
													A2($elm$json$Json$Decode$field, 'target', $elm$json$Json$Decode$string),
													A2(
														$author$project$Types$andMap,
														A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string),
														$elm$json$Json$Decode$succeed($author$project$Types$Toolchain)))))))))))))));
var $author$project$Types$toolchainResponseDecoder = A2(
	$elm$json$Json$Decode$map,
	$author$project$Types$ToolchainResponse,
	A2(
		$elm$json$Json$Decode$field,
		'toolchains',
		$elm$json$Json$Decode$list($author$project$Types$toolchainDecoder)));
var $author$project$Api$fetchToolchains = function (toMsg) {
	return $elm$http$Http$get(
		{
			a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$toolchainResponseDecoder),
			b: A2(
				$author$project$Api$apiUrl,
				_List_fromArray(
					['toolchains']),
				_List_Nil)
		});
};
var $author$project$Types$LogEntriesResponse = F3(
	function (checkpoint, total, entries) {
		return {cB: checkpoint, aG: entries, e8: total};
	});
var $author$project$Types$LogEntry = F8(
	function (seq, ts, kind, subject, version, sha256, actor, leaf_hash) {
		return {b9: actor, ax: kind, dG: leaf_hash, eE: seq, eH: sha256, eY: subject, fk: ts, b0: version};
	});
var $author$project$Types$logEntryDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'leaf_hash', $elm$json$Json$Decode$string),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'actor', $elm$json$Json$Decode$string),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'sha256', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'subject', $elm$json$Json$Decode$string),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'kind', $elm$json$Json$Decode$string),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'ts', $elm$json$Json$Decode$string),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'seq', $elm$json$Json$Decode$int),
								$elm$json$Json$Decode$succeed($author$project$Types$LogEntry)))))))));
var $elm$json$Json$Decode$map3 = _Json_map3;
var $author$project$Types$SignedCheckpoint = F7(
	function (origin, tree_size, root_hash, key_id, public_key_hex, signature_hex, signed_at) {
		return {dE: key_id, d_: origin, eb: public_key_hex, ez: root_hash, eI: signature_hex, eJ: signed_at, fj: tree_size};
	});
var $author$project$Types$signedCheckpointDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'signed_at', $elm$json$Json$Decode$string),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'signature_hex', $elm$json$Json$Decode$string),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'public_key_hex', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'key_id', $elm$json$Json$Decode$string),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'root_hash', $elm$json$Json$Decode$string),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'tree_size', $elm$json$Json$Decode$int),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'origin', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed($author$project$Types$SignedCheckpoint))))))));
var $author$project$Types$logEntriesResponseDecoder = A4(
	$elm$json$Json$Decode$map3,
	$author$project$Types$LogEntriesResponse,
	A2($elm$json$Json$Decode$field, 'checkpoint', $author$project$Types$signedCheckpointDecoder),
	A2($elm$json$Json$Decode$field, 'total', $elm$json$Json$Decode$int),
	A2(
		$elm$json$Json$Decode$field,
		'entries',
		$elm$json$Json$Decode$list($author$project$Types$logEntryDecoder)));
var $author$project$Api$fetchTransparencyLog = function (toMsg) {
	return $elm$http$Http$get(
		{
			a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$logEntriesResponseDecoder),
			b: A2(
				$author$project$Api$apiUrl,
				_List_fromArray(
					['log', 'entries']),
				_List_fromArray(
					[
						A2($elm$url$Url$Builder$string, 'limit', '50')
					]))
		});
};
var $author$project$Types$GotAdvisories = function (a) {
	return {$: 50, a: a};
};
var $author$project$Types$GotCrater = function (a) {
	return {$: 44, a: a};
};
var $author$project$Types$GotGold = function (a) {
	return {$: 45, a: a};
};
var $author$project$Types$GotRebuilds = function (a) {
	return {$: 46, a: a};
};
var $author$project$Types$GotSeedAdvisories = function (a) {
	return {$: 51, a: a};
};
var $author$project$Types$GotSeedBenchmarks = function (a) {
	return {$: 6, a: a};
};
var $author$project$Types$GotSeedDetail = function (a) {
	return {$: 4, a: a};
};
var $author$project$Types$GotSeedInterface = function (a) {
	return {$: 5, a: a};
};
var $author$project$Types$GotSeedScore = function (a) {
	return {$: 7, a: a};
};
var $author$project$Types$SecurityAdvisory = function (id) {
	return function (seed_name) {
		return function (affected_versions) {
			return function (patched_versions) {
				return function (severity) {
					return function (summary) {
						return function (details) {
							return function (cve_id) {
								return function (references) {
									return function (status) {
										return function (published_by) {
											return function (published_at) {
												return function (updated_at) {
													return {cd: affected_versions, cU: cve_id, cY: details, T: id, d2: patched_versions, aM: published_at, ec: published_by, ep: references, aP: seed_name, eG: severity, eS: status, bQ: summary, bY: updated_at};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$SevCritical = 0;
var $author$project$Types$SevHigh = 1;
var $author$project$Types$SevLow = 3;
var $author$project$Types$SevMedium = 2;
var $author$project$Types$SevUnknown = 4;
var $elm$core$String$toLower = _String_toLower;
var $author$project$Types$advisorySeverityDecoder = A2(
	$elm$json$Json$Decode$map,
	function (s) {
		var _v0 = $elm$core$String$toLower(
			$elm$core$String$trim(s));
		switch (_v0) {
			case 'critical':
				return 0;
			case 'high':
				return 1;
			case 'medium':
				return 2;
			case 'moderate':
				return 2;
			case 'low':
				return 3;
			default:
				return 4;
		}
	},
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'severity', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$succeed('unknown')
			])));
var $author$project$Types$AdvisoryActive = 0;
var $author$project$Types$AdvisoryWithdrawn = 1;
var $author$project$Types$advisoryStatusDecoder = A2(
	$elm$json$Json$Decode$map,
	function (s) {
		return ($elm$core$String$toLower(
			$elm$core$String$trim(s)) === 'withdrawn') ? 1 : 0;
	},
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'status', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$succeed('active')
			])));
var $author$project$Types$securityAdvisoryDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'updated_at', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$succeed('')
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'published_at', $elm$json$Json$Decode$string),
					$elm$json$Json$Decode$succeed('')
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'published_by', $elm$json$Json$Decode$string),
						$elm$json$Json$Decode$succeed('')
					])),
			A2(
				$author$project$Types$andMap,
				$author$project$Types$advisoryStatusDecoder,
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2(
								$elm$json$Json$Decode$field,
								'references',
								$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
								$elm$json$Json$Decode$succeed(_List_Nil)
							])),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2(
									$elm$json$Json$Decode$field,
									'cve_id',
									$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
									$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
								])),
						A2(
							$author$project$Types$andMap,
							$elm$json$Json$Decode$oneOf(
								_List_fromArray(
									[
										A2($elm$json$Json$Decode$field, 'details', $elm$json$Json$Decode$string),
										$elm$json$Json$Decode$succeed('')
									])),
							A2(
								$author$project$Types$andMap,
								$elm$json$Json$Decode$oneOf(
									_List_fromArray(
										[
											A2($elm$json$Json$Decode$field, 'summary', $elm$json$Json$Decode$string),
											$elm$json$Json$Decode$succeed('')
										])),
								A2(
									$author$project$Types$andMap,
									$author$project$Types$advisorySeverityDecoder,
									A2(
										$author$project$Types$andMap,
										$elm$json$Json$Decode$oneOf(
											_List_fromArray(
												[
													A2(
													$elm$json$Json$Decode$field,
													'patched_versions',
													$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
													$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
												])),
										A2(
											$author$project$Types$andMap,
											$elm$json$Json$Decode$oneOf(
												_List_fromArray(
													[
														A2($elm$json$Json$Decode$field, 'affected_versions', $elm$json$Json$Decode$string),
														$elm$json$Json$Decode$succeed('')
													])),
											A2(
												$author$project$Types$andMap,
												A2($elm$json$Json$Decode$field, 'seed_name', $elm$json$Json$Decode$string),
												A2(
													$author$project$Types$andMap,
													$elm$json$Json$Decode$oneOf(
														_List_fromArray(
															[
																A2($elm$json$Json$Decode$field, 'id', $elm$json$Json$Decode$string),
																$elm$json$Json$Decode$succeed('')
															])),
													$elm$json$Json$Decode$succeed($author$project$Types$SecurityAdvisory))))))))))))));
var $author$project$Types$advisoriesResponseDecoder = A2(
	$elm$json$Json$Decode$field,
	'advisories',
	$elm$json$Json$Decode$list($author$project$Types$securityAdvisoryDecoder));
var $author$project$Api$fetchAdvisories = function (toMsg) {
	return $elm$http$Http$get(
		{
			a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$advisoriesResponseDecoder),
			b: A2(
				$author$project$Api$apiUrl,
				_List_fromArray(
					['advisories']),
				_List_Nil)
		});
};
var $author$project$Types$CraterData = function (generated_at) {
	return function (pass_rate_pct) {
		return function (total) {
			return function (proved) {
				return function (refused) {
					return function (compile_error) {
						return function (timeout) {
							return function (skipped) {
								return function (median_ms) {
									return function (p95_ms) {
										return function (min_ms) {
											return function (max_ms) {
												return function (total_steps) {
													return function (failure_buckets) {
														return function (packages) {
															return {cF: compile_error, di: failure_buckets, bc: generated_at, dK: max_ms, dM: median_ms, dO: min_ms, d0: p95_ms, bw: packages, d1: pass_rate_pct, ay: proved, eq: refused, eL: skipped, Z: timeout, e8: total, fh: total_steps};
														};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$CraterFailureBucket = F2(
	function (count, examples) {
		return {cL: count, dc: examples};
	});
var $author$project$Types$craterFailureBucketDecoder = A3(
	$elm$json$Json$Decode$map2,
	$author$project$Types$CraterFailureBucket,
	A2($elm$json$Json$Decode$field, 'count', $elm$json$Json$Decode$int),
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2(
				$elm$json$Json$Decode$field,
				'examples',
				$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
				$elm$json$Json$Decode$succeed(_List_Nil)
			])));
var $author$project$Types$CraterPackage = function (name) {
	return function (version) {
		return function (owner_username) {
			return function (downloads) {
				return function (has_benchmark) {
					return function (stratum) {
						return function (anthropic_status) {
							return function (anthropic_grade) {
								return function (anthropic_spec_score) {
									return function (preview4_status) {
										return function (preview4_ms) {
											return function (preview4_steps) {
												return function (preview4_error) {
													return function (category) {
														return {cf: anthropic_grade, cg: anthropic_spec_score, ch: anthropic_status, cw: category, Q: downloads, bh: has_benchmark, bs: name, d$: owner_username, d3: preview4_error, d4: preview4_ms, d5: preview4_status, d6: preview4_steps, eV: stratum, b0: version};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$craterPackageDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'category', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$succeed('')
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'preview4_error', $elm$json$Json$Decode$string),
					$elm$json$Json$Decode$succeed('')
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2(
						$elm$json$Json$Decode$field,
						'preview4_steps',
						$elm$json$Json$Decode$nullable($elm$json$Json$Decode$int)),
						$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2(
							$elm$json$Json$Decode$field,
							'preview4_ms',
							$elm$json$Json$Decode$nullable($elm$json$Json$Decode$int)),
							$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
						])),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2($elm$json$Json$Decode$field, 'preview4_status', $elm$json$Json$Decode$string),
								$elm$json$Json$Decode$succeed('')
							])),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2($elm$json$Json$Decode$field, 'anthropic_spec_score', $elm$json$Json$Decode$int),
									$elm$json$Json$Decode$succeed(0)
								])),
						A2(
							$author$project$Types$andMap,
							$elm$json$Json$Decode$oneOf(
								_List_fromArray(
									[
										A2($elm$json$Json$Decode$field, 'anthropic_grade', $elm$json$Json$Decode$string),
										$elm$json$Json$Decode$succeed('')
									])),
							A2(
								$author$project$Types$andMap,
								$elm$json$Json$Decode$oneOf(
									_List_fromArray(
										[
											A2($elm$json$Json$Decode$field, 'anthropic_status', $elm$json$Json$Decode$string),
											$elm$json$Json$Decode$succeed('')
										])),
								A2(
									$author$project$Types$andMap,
									$elm$json$Json$Decode$oneOf(
										_List_fromArray(
											[
												A2($elm$json$Json$Decode$field, 'stratum', $elm$json$Json$Decode$string),
												$elm$json$Json$Decode$succeed('')
											])),
									A2(
										$author$project$Types$andMap,
										$elm$json$Json$Decode$oneOf(
											_List_fromArray(
												[
													A2($elm$json$Json$Decode$field, 'has_benchmark', $elm$json$Json$Decode$bool),
													$elm$json$Json$Decode$succeed(false)
												])),
										A2(
											$author$project$Types$andMap,
											$elm$json$Json$Decode$oneOf(
												_List_fromArray(
													[
														A2($elm$json$Json$Decode$field, 'downloads', $elm$json$Json$Decode$int),
														$elm$json$Json$Decode$succeed(0)
													])),
											A2(
												$author$project$Types$andMap,
												$elm$json$Json$Decode$oneOf(
													_List_fromArray(
														[
															A2(
															$elm$json$Json$Decode$field,
															'owner_username',
															$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
															$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
														])),
												A2(
													$author$project$Types$andMap,
													A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string),
													A2(
														$author$project$Types$andMap,
														A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
														$elm$json$Json$Decode$succeed($author$project$Types$CraterPackage)))))))))))))));
var $elm$core$Dict$fromList = function (assocs) {
	return A3(
		$elm$core$List$foldl,
		F2(
			function (_v0, dict) {
				var key = _v0.a;
				var value = _v0.b;
				return A3($elm$core$Dict$insert, key, value, dict);
			}),
		$elm$core$Dict$empty,
		assocs);
};
var $elm$json$Json$Decode$keyValuePairs = _Json_decodeKeyValuePairs;
var $elm$json$Json$Decode$dict = function (decoder) {
	return A2(
		$elm$json$Json$Decode$map,
		$elm$core$Dict$fromList,
		$elm$json$Json$Decode$keyValuePairs(decoder));
};
var $author$project$Types$craterDataDecoder = A2(
	$author$project$Types$andMap,
	A2(
		$elm$json$Json$Decode$field,
		'packages',
		$elm$json$Json$Decode$list($author$project$Types$craterPackageDecoder)),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'failure_buckets',
			$elm$json$Json$Decode$dict($author$project$Types$craterFailureBucketDecoder)),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'total_steps', $elm$json$Json$Decode$int),
						$elm$json$Json$Decode$succeed(0)
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2(
							$elm$json$Json$Decode$field,
							'proved_timing_ms',
							A2($elm$json$Json$Decode$field, 'max_ms', $elm$json$Json$Decode$int)),
							$elm$json$Json$Decode$succeed(0)
						])),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2(
								$elm$json$Json$Decode$field,
								'proved_timing_ms',
								A2($elm$json$Json$Decode$field, 'min_ms', $elm$json$Json$Decode$int)),
								$elm$json$Json$Decode$succeed(0)
							])),
					A2(
						$author$project$Types$andMap,
						A2(
							$elm$json$Json$Decode$field,
							'proved_timing_ms',
							A2($elm$json$Json$Decode$field, 'p95_ms', $elm$json$Json$Decode$int)),
						A2(
							$author$project$Types$andMap,
							A2(
								$elm$json$Json$Decode$field,
								'proved_timing_ms',
								A2($elm$json$Json$Decode$field, 'median_ms', $elm$json$Json$Decode$int)),
							A2(
								$author$project$Types$andMap,
								$elm$json$Json$Decode$oneOf(
									_List_fromArray(
										[
											A2(
											$elm$json$Json$Decode$field,
											'totals',
											A2($elm$json$Json$Decode$field, 'skipped', $elm$json$Json$Decode$int)),
											$elm$json$Json$Decode$succeed(0)
										])),
								A2(
									$author$project$Types$andMap,
									$elm$json$Json$Decode$oneOf(
										_List_fromArray(
											[
												A2(
												$elm$json$Json$Decode$field,
												'totals',
												A2($elm$json$Json$Decode$field, 'timeout', $elm$json$Json$Decode$int)),
												$elm$json$Json$Decode$succeed(0)
											])),
									A2(
										$author$project$Types$andMap,
										$elm$json$Json$Decode$oneOf(
											_List_fromArray(
												[
													A2(
													$elm$json$Json$Decode$field,
													'totals',
													A2($elm$json$Json$Decode$field, 'compile_error', $elm$json$Json$Decode$int)),
													$elm$json$Json$Decode$succeed(0)
												])),
										A2(
											$author$project$Types$andMap,
											A2(
												$elm$json$Json$Decode$field,
												'totals',
												A2($elm$json$Json$Decode$field, 'refused', $elm$json$Json$Decode$int)),
											A2(
												$author$project$Types$andMap,
												A2(
													$elm$json$Json$Decode$field,
													'totals',
													A2($elm$json$Json$Decode$field, 'proved', $elm$json$Json$Decode$int)),
												A2(
													$author$project$Types$andMap,
													A2(
														$elm$json$Json$Decode$field,
														'totals',
														A2($elm$json$Json$Decode$field, 'total', $elm$json$Json$Decode$int)),
													A2(
														$author$project$Types$andMap,
														A2($elm$json$Json$Decode$field, 'pass_rate_pct', $elm$json$Json$Decode$float),
														A2(
															$author$project$Types$andMap,
															A2($elm$json$Json$Decode$field, 'generated_at', $elm$json$Json$Decode$string),
															$elm$json$Json$Decode$succeed($author$project$Types$CraterData))))))))))))))));
var $author$project$Api$fetchCrater = function (toMsg) {
	return $elm$http$Http$get(
		{
			a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$craterDataDecoder),
			b: A2(
				$author$project$Api$apiUrl,
				_List_fromArray(
					['crater']),
				_List_Nil)
		});
};
var $author$project$Types$GoldData = F7(
	function (generated_at, ecosystem_total_seeds, ecosystem_total_versions, ecosystem_total_benchmarks, ecosystem_total_downloads, domain_counts, packages) {
		return {c$: domain_counts, c4: ecosystem_total_benchmarks, c5: ecosystem_total_downloads, c6: ecosystem_total_seeds, c7: ecosystem_total_versions, bc: generated_at, bw: packages};
	});
var $author$project$Types$GoldPackage = function (rank) {
	return function (name) {
		return function (version) {
			return function (domain) {
				return function (description) {
					return function (repository) {
						return function (owner) {
							return function (downloads) {
								return function (verified) {
									return function (zero_sorry) {
										return function (spec_score) {
											return function (grade) {
												return function (has_benchmark) {
													return function (benchmark_highlight) {
														return function (proof_tier) {
															return function (proof_tier_label) {
																return function (why_gold) {
																	return {cm: benchmark_highlight, aw: description, c_: domain, Q: downloads, aI: grade, bh: has_benchmark, bs: name, bv: owner, V: proof_tier, ag: proof_tier_label, ee: rank, aN: repository, eO: spec_score, fy: verified, b0: version, fF: why_gold, fH: zero_sorry};
																};
															};
														};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$goldPackageDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'why_gold', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$succeed('')
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'proof_tier_label', $elm$json$Json$Decode$string),
					$elm$json$Json$Decode$succeed('')
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'proof_tier', $elm$json$Json$Decode$string),
						$elm$json$Json$Decode$succeed('')
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2($elm$json$Json$Decode$field, 'benchmark_highlight', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed('')
						])),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2($elm$json$Json$Decode$field, 'has_benchmark', $elm$json$Json$Decode$bool),
								$elm$json$Json$Decode$succeed(false)
							])),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2($elm$json$Json$Decode$field, 'grade', $elm$json$Json$Decode$string),
									$elm$json$Json$Decode$succeed('')
								])),
						A2(
							$author$project$Types$andMap,
							$elm$json$Json$Decode$oneOf(
								_List_fromArray(
									[
										A2($elm$json$Json$Decode$field, 'spec_score', $elm$json$Json$Decode$int),
										$elm$json$Json$Decode$succeed(0)
									])),
							A2(
								$author$project$Types$andMap,
								$elm$json$Json$Decode$oneOf(
									_List_fromArray(
										[
											A2($elm$json$Json$Decode$field, 'zero_sorry', $elm$json$Json$Decode$bool),
											$elm$json$Json$Decode$succeed(false)
										])),
								A2(
									$author$project$Types$andMap,
									$elm$json$Json$Decode$oneOf(
										_List_fromArray(
											[
												A2($elm$json$Json$Decode$field, 'verified', $elm$json$Json$Decode$bool),
												$elm$json$Json$Decode$succeed(false)
											])),
									A2(
										$author$project$Types$andMap,
										$elm$json$Json$Decode$oneOf(
											_List_fromArray(
												[
													A2($elm$json$Json$Decode$field, 'downloads', $elm$json$Json$Decode$int),
													$elm$json$Json$Decode$succeed(0)
												])),
										A2(
											$author$project$Types$andMap,
											$elm$json$Json$Decode$oneOf(
												_List_fromArray(
													[
														A2($elm$json$Json$Decode$field, 'owner', $elm$json$Json$Decode$string),
														$elm$json$Json$Decode$succeed('')
													])),
											A2(
												$author$project$Types$andMap,
												$elm$json$Json$Decode$oneOf(
													_List_fromArray(
														[
															A2($elm$json$Json$Decode$field, 'repository', $elm$json$Json$Decode$string),
															$elm$json$Json$Decode$succeed('')
														])),
												A2(
													$author$project$Types$andMap,
													$elm$json$Json$Decode$oneOf(
														_List_fromArray(
															[
																A2($elm$json$Json$Decode$field, 'description', $elm$json$Json$Decode$string),
																$elm$json$Json$Decode$succeed('')
															])),
													A2(
														$author$project$Types$andMap,
														A2($elm$json$Json$Decode$field, 'domain', $elm$json$Json$Decode$string),
														A2(
															$author$project$Types$andMap,
															A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string),
															A2(
																$author$project$Types$andMap,
																A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
																A2(
																	$author$project$Types$andMap,
																	A2($elm$json$Json$Decode$field, 'rank', $elm$json$Json$Decode$int),
																	$elm$json$Json$Decode$succeed($author$project$Types$GoldPackage))))))))))))))))));
var $author$project$Types$goldDataDecoder = A2(
	$author$project$Types$andMap,
	A2(
		$elm$json$Json$Decode$field,
		'gold_standard_top50',
		A2(
			$elm$json$Json$Decode$field,
			'packages',
			$elm$json$Json$Decode$list($author$project$Types$goldPackageDecoder))),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'gold_standard_top50',
			A2(
				$elm$json$Json$Decode$field,
				'domain_counts',
				$elm$json$Json$Decode$dict($elm$json$Json$Decode$int))),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2(
						$elm$json$Json$Decode$field,
						'ecosystem_stats',
						A2($elm$json$Json$Decode$field, 'total_seed_downloads', $elm$json$Json$Decode$int)),
						$elm$json$Json$Decode$succeed(0)
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2(
							$elm$json$Json$Decode$field,
							'ecosystem_stats',
							A2($elm$json$Json$Decode$field, 'total_benchmarks', $elm$json$Json$Decode$int)),
							$elm$json$Json$Decode$succeed(0)
						])),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2(
								$elm$json$Json$Decode$field,
								'ecosystem_stats',
								A2($elm$json$Json$Decode$field, 'total_versions', $elm$json$Json$Decode$int)),
								$elm$json$Json$Decode$succeed(0)
							])),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2(
									$elm$json$Json$Decode$field,
									'ecosystem_stats',
									A2($elm$json$Json$Decode$field, 'total_seeds', $elm$json$Json$Decode$int)),
									$elm$json$Json$Decode$succeed(0)
								])),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'generated_at', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed($author$project$Types$GoldData))))))));
var $author$project$Api$fetchGold = function (toMsg) {
	return $elm$http$Http$get(
		{
			a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$goldDataDecoder),
			b: A2(
				$author$project$Api$apiUrl,
				_List_fromArray(
					['gold']),
				_List_Nil)
		});
};
var $author$project$Types$RebuildsResponse = function (rebuilds) {
	return {bD: rebuilds};
};
var $author$project$Types$RebuildEntry = function (version) {
	return function (target) {
		return function (commit) {
			return function (rebuilt_by) {
				return function (expected_rattle_sha256) {
					return function (rebuilt_rattle_sha256) {
						return function (exact_match) {
							return function (earlier_rattle_compiler_given) {
								return function (finished_at) {
									return function (elapsed_seconds) {
										return function (host) {
											return {cE: commit, c2: earlier_rattle_compiler_given, c9: elapsed_seconds, db: exact_match, dd: expected_rattle_sha256, dk: finished_at, dB: host, em: rebuilt_by, en: rebuilt_rattle_sha256, bS: target, b0: version};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$RebuildHost = F4(
	function (cpu_model, vcpus, ram_gb, rustc_version) {
		return {cR: cpu_model, ed: ram_gb, eA: rustc_version, fw: vcpus};
	});
var $author$project$Types$rebuildHostDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'rustc_version', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$succeed('')
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'ram_gb', $elm$json$Json$Decode$float),
					$elm$json$Json$Decode$succeed(0)
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'vcpus', $elm$json$Json$Decode$int),
						$elm$json$Json$Decode$succeed(0)
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2($elm$json$Json$Decode$field, 'cpu_model', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed('')
						])),
				$elm$json$Json$Decode$succeed($author$project$Types$RebuildHost)))));
var $author$project$Types$rebuildEntryDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'host', $author$project$Types$rebuildHostDecoder),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'elapsed_seconds', $elm$json$Json$Decode$int),
					$elm$json$Json$Decode$succeed(0)
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'finished_at', $elm$json$Json$Decode$string),
						$elm$json$Json$Decode$succeed('')
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2($elm$json$Json$Decode$field, 'earlier_rattle_compiler_given', $elm$json$Json$Decode$bool),
							$elm$json$Json$Decode$succeed(false)
						])),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'exact_match', $elm$json$Json$Decode$bool),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'rebuilt_rattle_sha256', $elm$json$Json$Decode$string),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'expected_rattle_sha256', $elm$json$Json$Decode$string),
							A2(
								$author$project$Types$andMap,
								$elm$json$Json$Decode$oneOf(
									_List_fromArray(
										[
											A2($elm$json$Json$Decode$field, 'rebuilt_by', $elm$json$Json$Decode$string),
											$elm$json$Json$Decode$succeed('')
										])),
								A2(
									$author$project$Types$andMap,
									A2($elm$json$Json$Decode$field, 'commit', $elm$json$Json$Decode$string),
									A2(
										$author$project$Types$andMap,
										A2($elm$json$Json$Decode$field, 'target', $elm$json$Json$Decode$string),
										A2(
											$author$project$Types$andMap,
											A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string),
											$elm$json$Json$Decode$succeed($author$project$Types$RebuildEntry))))))))))));
var $author$project$Types$rebuildsResponseDecoder = A2(
	$elm$json$Json$Decode$map,
	$author$project$Types$RebuildsResponse,
	A2(
		$elm$json$Json$Decode$field,
		'rebuilds',
		$elm$json$Json$Decode$list($author$project$Types$rebuildEntryDecoder)));
var $author$project$Api$fetchRebuilds = function (toMsg) {
	return $elm$http$Http$get(
		{
			a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$rebuildsResponseDecoder),
			b: A2(
				$author$project$Api$apiUrl,
				_List_fromArray(
					['toolchains', 'rebuilds']),
				_List_Nil)
		});
};
var $author$project$Api$fetchSeedAdvisories = F2(
	function (name, toMsg) {
		return $elm$http$Http$get(
			{
				a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$advisoriesResponseDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['seeds', name, 'advisories']),
					_List_Nil)
			});
	});
var $author$project$Types$BenchmarksResponse = F2(
	function (seed, benchmarks) {
		return {cp: benchmarks, aO: seed};
	});
var $author$project$Types$BenchmarkRun = function (id) {
	return function (seed_name) {
		return function (seed_version) {
			return function (submitted_by) {
				return function (hardware_cpu) {
					return function (hardware_arch) {
						return function (hardware_cores) {
							return function (hardware_os) {
								return function (compiler_sha256) {
									return function (notes) {
										return function (entries) {
											return function (created_at) {
												return {aF: compiler_sha256, P: created_at, aG: entries, bf: hardware_arch, dw: hardware_cores, bg: hardware_cpu, dx: hardware_os, T: id, dV: notes, aP: seed_name, bJ: seed_version, bO: submitted_by};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$BenchmarkEntry = F7(
	function (_function, label, ns_per_op, throughput_mb_s, baseline_name, baseline_ns_per_op, speedup_x) {
		return {aX: baseline_name, aY: baseline_ns_per_op, bb: _function, bn: label, bt: ns_per_op, bN: speedup_x, bU: throughput_mb_s};
	});
var $author$project$Types$benchmarkEntryDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2(
				$elm$json$Json$Decode$field,
				'speedup_x',
				$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
				$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2(
					$elm$json$Json$Decode$field,
					'baseline_ns_per_op',
					$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
					$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'baseline_name', $elm$json$Json$Decode$string),
						$elm$json$Json$Decode$succeed('')
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2(
							$elm$json$Json$Decode$field,
							'throughput_mb_s',
							$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
							$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
						])),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'ns_per_op', $elm$json$Json$Decode$float),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2($elm$json$Json$Decode$field, 'label', $elm$json$Json$Decode$string),
									$elm$json$Json$Decode$succeed('')
								])),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'function', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed($author$project$Types$BenchmarkEntry))))))));
var $author$project$Types$benchmarkRunDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'created_at', $elm$json$Json$Decode$string),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'entries',
			$elm$json$Json$Decode$list($author$project$Types$benchmarkEntryDecoder)),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2($elm$json$Json$Decode$field, 'notes', $elm$json$Json$Decode$string),
						$elm$json$Json$Decode$succeed('')
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2($elm$json$Json$Decode$field, 'compiler_sha256', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed('')
						])),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'hardware_os', $elm$json$Json$Decode$string),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'hardware_cores', $elm$json$Json$Decode$int),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'hardware_arch', $elm$json$Json$Decode$string),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'hardware_cpu', $elm$json$Json$Decode$string),
								A2(
									$author$project$Types$andMap,
									A2($elm$json$Json$Decode$field, 'submitted_by', $elm$json$Json$Decode$string),
									A2(
										$author$project$Types$andMap,
										A2($elm$json$Json$Decode$field, 'seed_version', $elm$json$Json$Decode$string),
										A2(
											$author$project$Types$andMap,
											A2($elm$json$Json$Decode$field, 'seed_name', $elm$json$Json$Decode$string),
											A2(
												$author$project$Types$andMap,
												A2($elm$json$Json$Decode$field, 'id', $elm$json$Json$Decode$int),
												$elm$json$Json$Decode$succeed($author$project$Types$BenchmarkRun)))))))))))));
var $author$project$Types$benchmarksResponseDecoder = A3(
	$elm$json$Json$Decode$map2,
	$author$project$Types$BenchmarksResponse,
	A2($elm$json$Json$Decode$field, 'seed', $elm$json$Json$Decode$string),
	A2(
		$elm$json$Json$Decode$field,
		'benchmarks',
		$elm$json$Json$Decode$list($author$project$Types$benchmarkRunDecoder)));
var $author$project$Api$fetchSeedBenchmarks = F2(
	function (name, toMsg) {
		return $elm$http$Http$get(
			{
				a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$benchmarksResponseDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['seeds', name, 'benchmarks']),
					_List_Nil)
			});
	});
var $author$project$Types$SeedDetailData = function (name) {
	return function (kind) {
		return function (description) {
			return function (license) {
				return function (repository) {
					return function (keywords) {
						return function (downloads) {
							return function (latest_version) {
								return function (readme) {
									return function (reverse_dependencies) {
										return function (versions) {
											return function (closure) {
												return function (owner) {
													return function (score) {
														return {cC: closure, aw: description, Q: downloads, bm: keywords, ax: kind, bo: latest_version, bq: license, bs: name, bv: owner, ej: readme, aN: repository, ev: reverse_dependencies, W: score, b2: versions};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$ClosureVerification = F7(
	function (verified_together, same_compiler, compiler_sha256, checked_packages, transitive_axioms, total_proof_holes, missing_dependencies) {
		return {cA: checked_packages, aF: compiler_sha256, dP: missing_dependencies, eB: same_compiler, fd: total_proof_holes, bW: transitive_axioms, b$: verified_together};
	});
var $author$project$Types$closureDecoder = A2(
	$author$project$Types$andMap,
	A2(
		$elm$json$Json$Decode$field,
		'missing_dependencies',
		$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'total_proof_holes', $elm$json$Json$Decode$int),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'transitive_axioms', $elm$json$Json$Decode$int),
			A2(
				$author$project$Types$andMap,
				A2(
					$elm$json$Json$Decode$field,
					'checked_packages',
					$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'compiler_sha256', $elm$json$Json$Decode$string),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'same_compiler', $elm$json$Json$Decode$bool),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'verified_together', $elm$json$Json$Decode$bool),
							$elm$json$Json$Decode$succeed($author$project$Types$ClosureVerification))))))));
var $author$project$Types$SeedScoreData = F8(
	function (seed, version, score, scoreTenths, max_score, grade, proof_tier, dimensions) {
		return {cZ: dimensions, aI: grade, dL: max_score, V: proof_tier, W: score, X: scoreTenths, aO: seed, b0: version};
	});
var $author$project$Types$ScoreDimensions = F4(
	function (verification, audit, rigor, ecosystem) {
		return {cl: audit, c3: ecosystem, ex: rigor, b_: verification};
	});
var $author$project$Types$ScoreDimension = F4(
	function (score, max, level, summary) {
		return {dH: level, dJ: max, W: score, bQ: summary};
	});
var $author$project$Types$scoreDimensionDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'summary', $elm$json$Json$Decode$string),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'level', $elm$json$Json$Decode$string),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'max', $elm$json$Json$Decode$int),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'score', $elm$json$Json$Decode$int),
				$elm$json$Json$Decode$succeed($author$project$Types$ScoreDimension)))));
var $author$project$Types$scoreDimensionsDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'ecosystem', $author$project$Types$scoreDimensionDecoder),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'rigor', $author$project$Types$scoreDimensionDecoder),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'audit', $author$project$Types$scoreDimensionDecoder),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'verification', $author$project$Types$scoreDimensionDecoder),
				$elm$json$Json$Decode$succeed($author$project$Types$ScoreDimensions)))));
var $author$project$Types$withScoreTenthsFallback = function (sc) {
	return (sc.X > 0) ? sc : _Utils_update(
		sc,
		{
			X: A2($elm$core$Basics$max, 0, sc.W * 10)
		});
};
var $author$project$Types$seedScoreDecoder = A2(
	$elm$json$Json$Decode$map,
	$author$project$Types$withScoreTenthsFallback,
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'dimensions', $author$project$Types$scoreDimensionsDecoder),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'proof_tier', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'grade', $elm$json$Json$Decode$string),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'max_score', $elm$json$Json$Decode$int),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2($elm$json$Json$Decode$field, 'score_tenths', $elm$json$Json$Decode$int),
									$elm$json$Json$Decode$succeed(0)
								])),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'score', $elm$json$Json$Decode$int),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string),
								A2(
									$author$project$Types$andMap,
									A2($elm$json$Json$Decode$field, 'seed', $elm$json$Json$Decode$string),
									$elm$json$Json$Decode$succeed($author$project$Types$SeedScoreData))))))))));
var $author$project$Types$SeedVersion = F8(
	function (version, edition, tarball_sha256, size_bytes, downloads, published_at, dependencies, verification) {
		return {cW: dependencies, Q: downloads, c8: edition, aM: published_at, bM: size_bytes, e_: tarball_sha256, b_: verification, b0: version};
	});
var $author$project$Types$Dependency = F3(
	function (name, version_req, optional) {
		return {bs: name, dZ: optional, b1: version_req};
	});
var $author$project$Types$dependencyDecoder = A4(
	$elm$json$Json$Decode$map3,
	$author$project$Types$Dependency,
	A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'version_req', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'optional', $elm$json$Json$Decode$bool));
var $author$project$Types$Verification = function (proved) {
	return function (axioms) {
		return function (unproved_modules) {
			return function (proof_holes) {
				return function (spec_files) {
					return function (proof_files) {
						return function (tests_passed) {
							return function (rattle_version) {
								return function (compiler_sha256) {
									return function (verified_at) {
										return function (unsafe_blocks) {
											return function (extern_fns) {
												return function (unconfined_fns) {
													return function (core_kernel_verified) {
														return function (mutation_tested) {
															return function (mutation_killed) {
																return function (mutation_survived) {
																	return function (couplet_version) {
																		return function (couplet_checked_fns) {
																			return function (couplet_one_liners) {
																				return function (couplet_couplets) {
																					return function (couplet_impossible) {
																						return function (rattle_guard_version) {
																							return function (rattle_guard_blocking) {
																								return function (proof_tier) {
																									return function (proof_tier_label) {
																										return function (best_speedup_x) {
																											return function (best_baseline_name) {
																												return function (best_ns_per_op) {
																													return {aW: axioms, a_: best_baseline_name, a$: best_ns_per_op, a0: best_speedup_x, aF: compiler_sha256, cK: core_kernel_verified, cM: couplet_checked_fns, cN: couplet_couplets, cO: couplet_impossible, cP: couplet_one_liners, cQ: couplet_version, dg: extern_fns, dQ: mutation_killed, dR: mutation_survived, dS: mutation_tested, d7: proof_files, bB: proof_holes, V: proof_tier, ag: proof_tier_label, ay: proved, ef: rattle_guard_blocking, eg: rattle_guard_version, ei: rattle_version, eN: spec_files, bT: tests_passed, fo: unconfined_fns, fp: unproved_modules, fq: unsafe_blocks, fz: verified_at};
																												};
																											};
																										};
																									};
																								};
																							};
																						};
																					};
																				};
																			};
																		};
																	};
																};
															};
														};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$verificationDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2(
				$elm$json$Json$Decode$field,
				'best_ns_per_op',
				$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
				$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2(
					$elm$json$Json$Decode$field,
					'best_baseline_name',
					$elm$json$Json$Decode$nullable($elm$json$Json$Decode$string)),
					$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
				])),
		A2(
			$author$project$Types$andMap,
			$elm$json$Json$Decode$oneOf(
				_List_fromArray(
					[
						A2(
						$elm$json$Json$Decode$field,
						'best_speedup_x',
						$elm$json$Json$Decode$nullable($elm$json$Json$Decode$float)),
						$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
					])),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2($elm$json$Json$Decode$field, 'proof_tier_label', $elm$json$Json$Decode$string),
							$elm$json$Json$Decode$succeed('')
						])),
				A2(
					$author$project$Types$andMap,
					$elm$json$Json$Decode$oneOf(
						_List_fromArray(
							[
								A2($elm$json$Json$Decode$field, 'proof_tier', $elm$json$Json$Decode$string),
								$elm$json$Json$Decode$succeed('')
							])),
					A2(
						$author$project$Types$andMap,
						$elm$json$Json$Decode$oneOf(
							_List_fromArray(
								[
									A2($elm$json$Json$Decode$field, 'rattle_guard_blocking', $elm$json$Json$Decode$int),
									$elm$json$Json$Decode$succeed(0)
								])),
						A2(
							$author$project$Types$andMap,
							$elm$json$Json$Decode$oneOf(
								_List_fromArray(
									[
										A2($elm$json$Json$Decode$field, 'rattle_guard_version', $elm$json$Json$Decode$string),
										$elm$json$Json$Decode$succeed('')
									])),
							A2(
								$author$project$Types$andMap,
								$elm$json$Json$Decode$oneOf(
									_List_fromArray(
										[
											A2($elm$json$Json$Decode$field, 'couplet_impossible', $elm$json$Json$Decode$int),
											$elm$json$Json$Decode$succeed(0)
										])),
								A2(
									$author$project$Types$andMap,
									$elm$json$Json$Decode$oneOf(
										_List_fromArray(
											[
												A2($elm$json$Json$Decode$field, 'couplet_couplets', $elm$json$Json$Decode$int),
												$elm$json$Json$Decode$succeed(0)
											])),
									A2(
										$author$project$Types$andMap,
										$elm$json$Json$Decode$oneOf(
											_List_fromArray(
												[
													A2($elm$json$Json$Decode$field, 'couplet_one_liners', $elm$json$Json$Decode$int),
													$elm$json$Json$Decode$succeed(0)
												])),
										A2(
											$author$project$Types$andMap,
											$elm$json$Json$Decode$oneOf(
												_List_fromArray(
													[
														A2($elm$json$Json$Decode$field, 'couplet_checked_fns', $elm$json$Json$Decode$int),
														$elm$json$Json$Decode$succeed(0)
													])),
											A2(
												$author$project$Types$andMap,
												$elm$json$Json$Decode$oneOf(
													_List_fromArray(
														[
															A2($elm$json$Json$Decode$field, 'couplet_version', $elm$json$Json$Decode$string),
															$elm$json$Json$Decode$succeed('')
														])),
												A2(
													$author$project$Types$andMap,
													$elm$json$Json$Decode$oneOf(
														_List_fromArray(
															[
																A2($elm$json$Json$Decode$field, 'mutation_survived', $elm$json$Json$Decode$int),
																$elm$json$Json$Decode$succeed(0)
															])),
													A2(
														$author$project$Types$andMap,
														$elm$json$Json$Decode$oneOf(
															_List_fromArray(
																[
																	A2($elm$json$Json$Decode$field, 'mutation_killed', $elm$json$Json$Decode$int),
																	$elm$json$Json$Decode$succeed(0)
																])),
														A2(
															$author$project$Types$andMap,
															$elm$json$Json$Decode$oneOf(
																_List_fromArray(
																	[
																		A2($elm$json$Json$Decode$field, 'mutation_tested', $elm$json$Json$Decode$int),
																		$elm$json$Json$Decode$succeed(0)
																	])),
															A2(
																$author$project$Types$andMap,
																$elm$json$Json$Decode$oneOf(
																	_List_fromArray(
																		[
																			A2($elm$json$Json$Decode$field, 'core_kernel_verified', $elm$json$Json$Decode$bool),
																			$elm$json$Json$Decode$succeed(false)
																		])),
																A2(
																	$author$project$Types$andMap,
																	$elm$json$Json$Decode$oneOf(
																		_List_fromArray(
																			[
																				A2($elm$json$Json$Decode$field, 'unconfined_fns', $elm$json$Json$Decode$int),
																				$elm$json$Json$Decode$succeed(0)
																			])),
																	A2(
																		$author$project$Types$andMap,
																		$elm$json$Json$Decode$oneOf(
																			_List_fromArray(
																				[
																					A2($elm$json$Json$Decode$field, 'extern_fns', $elm$json$Json$Decode$int),
																					$elm$json$Json$Decode$succeed(0)
																				])),
																		A2(
																			$author$project$Types$andMap,
																			$elm$json$Json$Decode$oneOf(
																				_List_fromArray(
																					[
																						A2($elm$json$Json$Decode$field, 'unsafe_blocks', $elm$json$Json$Decode$int),
																						$elm$json$Json$Decode$succeed(0)
																					])),
																			A2(
																				$author$project$Types$andMap,
																				A2($elm$json$Json$Decode$field, 'verified_at', $elm$json$Json$Decode$string),
																				A2(
																					$author$project$Types$andMap,
																					A2($elm$json$Json$Decode$field, 'compiler_sha256', $elm$json$Json$Decode$string),
																					A2(
																						$author$project$Types$andMap,
																						A2($elm$json$Json$Decode$field, 'rattle_version', $elm$json$Json$Decode$string),
																						A2(
																							$author$project$Types$andMap,
																							A2($elm$json$Json$Decode$field, 'tests_passed', $elm$json$Json$Decode$int),
																							A2(
																								$author$project$Types$andMap,
																								A2($elm$json$Json$Decode$field, 'proof_files', $elm$json$Json$Decode$int),
																								A2(
																									$author$project$Types$andMap,
																									A2($elm$json$Json$Decode$field, 'spec_files', $elm$json$Json$Decode$int),
																									A2(
																										$author$project$Types$andMap,
																										A2($elm$json$Json$Decode$field, 'proof_holes', $elm$json$Json$Decode$int),
																										A2(
																											$author$project$Types$andMap,
																											A2($elm$json$Json$Decode$field, 'unproved_modules', $elm$json$Json$Decode$int),
																											A2(
																												$author$project$Types$andMap,
																												A2($elm$json$Json$Decode$field, 'axioms', $elm$json$Json$Decode$int),
																												A2(
																													$author$project$Types$andMap,
																													A2($elm$json$Json$Decode$field, 'proved', $elm$json$Json$Decode$bool),
																													$elm$json$Json$Decode$succeed($author$project$Types$Verification))))))))))))))))))))))))))))));
var $author$project$Types$seedVersionDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'verification', $author$project$Types$verificationDecoder),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'dependencies',
			$elm$json$Json$Decode$list($author$project$Types$dependencyDecoder)),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'published_at', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'downloads', $elm$json$Json$Decode$int),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'size_bytes', $elm$json$Json$Decode$int),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'tarball_sha256', $elm$json$Json$Decode$string),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'edition', $elm$json$Json$Decode$string),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string),
								$elm$json$Json$Decode$succeed($author$project$Types$SeedVersion)))))))));
var $author$project$Types$seedDetailDecoder = A2(
	$author$project$Types$andMap,
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2(
				$elm$json$Json$Decode$field,
				'score',
				$elm$json$Json$Decode$nullable($author$project$Types$seedScoreDecoder)),
				$elm$json$Json$Decode$succeed($elm$core$Maybe$Nothing)
			])),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2($elm$json$Json$Decode$field, 'owner', $elm$json$Json$Decode$string),
					$elm$json$Json$Decode$succeed('maraca-official')
				])),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'closure', $author$project$Types$closureDecoder),
			A2(
				$author$project$Types$andMap,
				A2(
					$elm$json$Json$Decode$field,
					'versions',
					$elm$json$Json$Decode$list($author$project$Types$seedVersionDecoder)),
				A2(
					$author$project$Types$andMap,
					A2(
						$elm$json$Json$Decode$field,
						'reverse_dependencies',
						$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'readme', $elm$json$Json$Decode$string),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'latest_version', $elm$json$Json$Decode$string),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'downloads', $elm$json$Json$Decode$int),
								A2(
									$author$project$Types$andMap,
									A2(
										$elm$json$Json$Decode$field,
										'keywords',
										$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
									A2(
										$author$project$Types$andMap,
										A2($elm$json$Json$Decode$field, 'repository', $elm$json$Json$Decode$string),
										A2(
											$author$project$Types$andMap,
											A2($elm$json$Json$Decode$field, 'license', $elm$json$Json$Decode$string),
											A2(
												$author$project$Types$andMap,
												A2($elm$json$Json$Decode$field, 'description', $elm$json$Json$Decode$string),
												A2(
													$author$project$Types$andMap,
													A2($elm$json$Json$Decode$field, 'kind', $elm$json$Json$Decode$string),
													A2(
														$author$project$Types$andMap,
														A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
														$elm$json$Json$Decode$succeed($author$project$Types$SeedDetailData)))))))))))))));
var $author$project$Api$fetchSeedDetail = F2(
	function (name, toMsg) {
		return $elm$http$Http$get(
			{
				a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$seedDetailDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['seeds', name]),
					_List_Nil)
			});
	});
var $author$project$Types$SeedInterfaceData = F5(
	function (name, version, proof_summary, specs, specs_truncated) {
		return {bs: name, d8: proof_summary, eQ: specs, eR: specs_truncated, b0: version};
	});
var $author$project$Types$ProofSummary = function (proof_tier) {
	return function (proof_tier_label) {
		return function (proof_tier_explanation) {
			return function (crate_total) {
				return function (has_unsafe) {
					return function (pub_fn_count) {
						return function (full_spec_fn_count) {
							return function (bounds_only_fn_count) {
								return function (vacuous_fn_count) {
									return function (total_fn_count) {
										return function (never_panics_fn_count) {
											return function (unconfined_fn_count) {
												return function (guarantees) {
													return function (not_proven) {
														return function (contract_fns) {
															return function (weak_contract_fns) {
																return function (spec_theorems) {
																	return {cq: bounds_only_fn_count, cI: contract_fns, cS: crate_total, du: full_spec_fn_count, dv: guarantees, dy: has_unsafe, dT: never_panics_fn_count, dU: not_proven, V: proof_tier, d9: proof_tier_explanation, ag: proof_tier_label, ea: pub_fn_count, eP: spec_theorems, fb: total_fn_count, fn: unconfined_fn_count, fv: vacuous_fn_count, fD: weak_contract_fns};
																};
															};
														};
													};
												};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$ProofItem = F2(
	function (file, declaration) {
		return {cV: declaration, aH: file};
	});
var $author$project$Types$proofItemDecoder = A3(
	$elm$json$Json$Decode$map2,
	$author$project$Types$ProofItem,
	A2($elm$json$Json$Decode$field, 'file', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'declaration', $elm$json$Json$Decode$string));
var $author$project$Types$WeakContractFn = F4(
	function (file, name, strength, reason) {
		return {aH: file, bs: name, ek: reason, eW: strength};
	});
var $elm$json$Json$Decode$map4 = _Json_map4;
var $author$project$Types$weakContractFnDecoder = A5(
	$elm$json$Json$Decode$map4,
	$author$project$Types$WeakContractFn,
	A2($elm$json$Json$Decode$field, 'file', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'strength', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'reason', $elm$json$Json$Decode$string));
var $author$project$Types$proofSummaryDecoder = A2(
	$author$project$Types$andMap,
	A2(
		$elm$json$Json$Decode$field,
		'spec_theorems',
		$elm$json$Json$Decode$list($author$project$Types$proofItemDecoder)),
	A2(
		$author$project$Types$andMap,
		$elm$json$Json$Decode$oneOf(
			_List_fromArray(
				[
					A2(
					$elm$json$Json$Decode$field,
					'weak_contract_fns',
					$elm$json$Json$Decode$list($author$project$Types$weakContractFnDecoder)),
					$elm$json$Json$Decode$succeed(_List_Nil)
				])),
		A2(
			$author$project$Types$andMap,
			A2(
				$elm$json$Json$Decode$field,
				'contract_fns',
				$elm$json$Json$Decode$list($author$project$Types$proofItemDecoder)),
			A2(
				$author$project$Types$andMap,
				$elm$json$Json$Decode$oneOf(
					_List_fromArray(
						[
							A2(
							$elm$json$Json$Decode$field,
							'not_proven',
							$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
							$elm$json$Json$Decode$succeed(_List_Nil)
						])),
				A2(
					$author$project$Types$andMap,
					A2(
						$elm$json$Json$Decode$field,
						'guarantees',
						$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'unconfined_fn_count', $elm$json$Json$Decode$int),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'never_panics_fn_count', $elm$json$Json$Decode$int),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'total_fn_count', $elm$json$Json$Decode$int),
								A2(
									$author$project$Types$andMap,
									$elm$json$Json$Decode$oneOf(
										_List_fromArray(
											[
												A2($elm$json$Json$Decode$field, 'vacuous_fn_count', $elm$json$Json$Decode$int),
												$elm$json$Json$Decode$succeed(0)
											])),
									A2(
										$author$project$Types$andMap,
										$elm$json$Json$Decode$oneOf(
											_List_fromArray(
												[
													A2($elm$json$Json$Decode$field, 'bounds_only_fn_count', $elm$json$Json$Decode$int),
													$elm$json$Json$Decode$succeed(0)
												])),
										A2(
											$author$project$Types$andMap,
											$elm$json$Json$Decode$oneOf(
												_List_fromArray(
													[
														A2($elm$json$Json$Decode$field, 'full_spec_fn_count', $elm$json$Json$Decode$int),
														$elm$json$Json$Decode$succeed(0)
													])),
											A2(
												$author$project$Types$andMap,
												A2($elm$json$Json$Decode$field, 'pub_fn_count', $elm$json$Json$Decode$int),
												A2(
													$author$project$Types$andMap,
													A2($elm$json$Json$Decode$field, 'has_unsafe', $elm$json$Json$Decode$bool),
													A2(
														$author$project$Types$andMap,
														A2($elm$json$Json$Decode$field, 'crate_total', $elm$json$Json$Decode$bool),
														A2(
															$author$project$Types$andMap,
															$elm$json$Json$Decode$oneOf(
																_List_fromArray(
																	[
																		A2($elm$json$Json$Decode$field, 'proof_tier_explanation', $elm$json$Json$Decode$string),
																		$elm$json$Json$Decode$succeed('')
																	])),
															A2(
																$author$project$Types$andMap,
																$elm$json$Json$Decode$oneOf(
																	_List_fromArray(
																		[
																			A2($elm$json$Json$Decode$field, 'proof_tier_label', $elm$json$Json$Decode$string),
																			$elm$json$Json$Decode$succeed('Total & Panic-Free')
																		])),
																A2(
																	$author$project$Types$andMap,
																	$elm$json$Json$Decode$oneOf(
																		_List_fromArray(
																			[
																				A2($elm$json$Json$Decode$field, 'proof_tier', $elm$json$Json$Decode$string),
																				$elm$json$Json$Decode$succeed('total_safe')
																			])),
																	$elm$json$Json$Decode$succeed($author$project$Types$ProofSummary))))))))))))))))));
var $author$project$Types$SpecFile = F2(
	function (file, content) {
		return {cG: content, aH: file};
	});
var $author$project$Types$specFileDecoder = A3(
	$elm$json$Json$Decode$map2,
	$author$project$Types$SpecFile,
	A2($elm$json$Json$Decode$field, 'file', $elm$json$Json$Decode$string),
	A2($elm$json$Json$Decode$field, 'content', $elm$json$Json$Decode$string));
var $author$project$Types$seedInterfaceDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'specs_truncated', $elm$json$Json$Decode$bool),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'specs',
			$elm$json$Json$Decode$list($author$project$Types$specFileDecoder)),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'proof_summary', $author$project$Types$proofSummaryDecoder),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'version', $elm$json$Json$Decode$string),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
					$elm$json$Json$Decode$succeed($author$project$Types$SeedInterfaceData))))));
var $author$project$Api$fetchSeedInterface = F2(
	function (name, toMsg) {
		return $elm$http$Http$get(
			{
				a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$seedInterfaceDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['seeds', name, 'interface']),
					_List_Nil)
			});
	});
var $author$project$Api$fetchSeedScore = F2(
	function (name, toMsg) {
		return $elm$http$Http$get(
			{
				a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$seedScoreDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['seeds', name, 'score']),
					_List_Nil)
			});
	});
var $elm$core$Platform$Cmd$none = $elm$core$Platform$Cmd$batch(_List_Nil);
var $author$project$Main$loadDetail = function (route) {
	switch (route.$) {
		case 6:
			var name = route.a;
			return $elm$core$Platform$Cmd$batch(
				_List_fromArray(
					[
						A2($author$project$Api$fetchSeedDetail, name, $author$project$Types$GotSeedDetail),
						A2($author$project$Api$fetchSeedInterface, name, $author$project$Types$GotSeedInterface),
						A2($author$project$Api$fetchSeedBenchmarks, name, $author$project$Types$GotSeedBenchmarks),
						A2($author$project$Api$fetchSeedScore, name, $author$project$Types$GotSeedScore),
						A2($author$project$Api$fetchSeedAdvisories, name, $author$project$Types$GotSeedAdvisories)
					]));
		case 8:
			return $author$project$Api$fetchTransparencyLog($author$project$Types$GotTransparencyLog);
		case 3:
			return $author$project$Api$fetchBenchmarkLeaderboard($author$project$Types$GotLeaderboard);
		case 11:
			return $author$project$Api$fetchCrater($author$project$Types$GotCrater);
		case 12:
			return $author$project$Api$fetchGold($author$project$Types$GotGold);
		case 14:
			return A6($author$project$Api$fetchSeeds, '', false, $elm$core$Maybe$Nothing, $elm$core$Maybe$Nothing, 0, $author$project$Types$GotAllPackages);
		case 7:
			return $author$project$Api$fetchRebuilds($author$project$Types$GotRebuilds);
		case 13:
			return $author$project$Api$fetchAdvisories($author$project$Types$GotAdvisories);
		default:
			return $elm$core$Platform$Cmd$none;
	}
};
var $author$project$Main$paramValueOf = F2(
	function (url, k) {
		return A2(
			$author$project$Main$paramValue,
			$author$project$Main$parseQueryPairs(
				$author$project$Main$extractQuery(url)),
			k);
	});
var $author$project$Main$init = F3(
	function (savedSession, url, key) {
		var route = $author$project$Main$parseRoute(url);
		var maybeSession = $elm$core$String$isEmpty(
			$elm$core$String$trim(savedSession)) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(
			$elm$core$String$trim(savedSession));
		var initialSort = _Utils_eq(route, $author$project$Types$Rankings) ? 1 : 0;
		var initialData = function () {
			var d = $author$project$Main$emptyData(route);
			return _Utils_update(
				d,
				{
					F: $author$project$Main$currentTab(url),
					t: A2($author$project$Main$paramValueOf, url, 'from'),
					u: A2($author$project$Main$paramValueOf, url, 'to'),
					q: maybeSession,
					r: initialSort
				});
		}();
		var authCmds = function () {
			if (!maybeSession.$) {
				var tok = maybeSession.a;
				return _List_fromArray(
					[
						A2($author$project$Api$fetchMe, tok, $author$project$Types$GotMe),
						A2($author$project$Api$fetchTokens, tok, $author$project$Types$GotTokens)
					]);
			} else {
				return _List_Nil;
			}
		}();
		return _Utils_Tuple2(
			A2($author$project$Types$Ready, key, initialData),
			$elm$core$Platform$Cmd$batch(
				_Utils_ap(
					_List_fromArray(
						[
							$author$project$Api$fetchHealth($author$project$Types$GotHealth),
							A6($author$project$Api$fetchSeeds, '', false, $elm$core$Maybe$Nothing, $elm$core$Maybe$Nothing, 0, $author$project$Types$GotAllPackages),
							A5($author$project$Main$fetchForRoute, route, '', false, $elm$core$Maybe$Nothing, initialSort),
							$author$project$Api$fetchToolchains($author$project$Types$GotToolchains),
							$author$project$Api$fetchTransparencyLog($author$project$Types$GotTransparencyLog),
							$author$project$Api$fetchBenchmarkLeaderboard($author$project$Types$GotLeaderboard),
							$author$project$Main$loadDetail(route)
						]),
					authCmds)));
	});
var $author$project$Types$LoadFailed = F2(
	function (a, b) {
		return {$: 1, a: a, b: b};
	});
var $author$project$Types$DetailFailed = function (a) {
	return {$: 2, a: a};
};
var $author$project$Types$DiffFailed = function (a) {
	return {$: 3, a: a};
};
var $author$project$Types$DiffLoaded = function (a) {
	return {$: 2, a: a};
};
var $author$project$Types$DiffLoading = F2(
	function (a, b) {
		return {$: 1, a: a, b: b};
	});
var $author$project$Types$Failure = function (a) {
	return {$: 2, a: a};
};
var $author$project$Types$GotAuthResult = function (a) {
	return {$: 32, a: a};
};
var $author$project$Types$GotCreatedToken = function (a) {
	return {$: 39, a: a};
};
var $author$project$Types$GotDeleteSeed = function (a) {
	return {$: 43, a: a};
};
var $author$project$Types$GotLogout = function (a) {
	return {$: 35, a: a};
};
var $author$project$Types$GotRevokeToken = function (a) {
	return {$: 41, a: a};
};
var $author$project$Types$GotVersionDiff = function (a) {
	return {$: 61, a: a};
};
var $author$project$Types$Loaded = function (a) {
	return {$: 3, a: a};
};
var $author$project$Types$Success = function (a) {
	return {$: 3, a: a};
};
var $author$project$Views$builderShareHash = function (pkgs) {
	var joined = A2(
		$elm$core$String$join,
		',',
		A2($elm$core$List$map, $elm$url$Url$percentEncode, pkgs));
	return $elm$core$String$isEmpty(joined) ? '/builder' : ('/builder?pkgs=' + joined);
};
var $elm$json$Json$Encode$string = _Json_wrap;
var $author$project$Main$copyToClipboard = _Platform_outgoingPort('copyToClipboard', $elm$json$Json$Encode$string);
var $author$project$Types$CreatedApiToken = F6(
	function (id, name, token, token_prefix, scope, created_at) {
		return {P: created_at, T: id, bs: name, bI: scope, e7: token, bV: token_prefix};
	});
var $author$project$Types$createdApiTokenDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'created_at', $elm$json$Json$Decode$string),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'scope', $elm$json$Json$Decode$string),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'token_prefix', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'token', $elm$json$Json$Decode$string),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'id', $elm$json$Json$Decode$int),
						$elm$json$Json$Decode$succeed($author$project$Types$CreatedApiToken)))))));
var $elm$http$Http$jsonBody = function (value) {
	return A2(
		_Http_pair,
		'application/json',
		A2($elm$json$Json$Encode$encode, 0, value));
};
var $elm$json$Json$Encode$object = function (pairs) {
	return _Json_wrap(
		A3(
			$elm$core$List$foldl,
			F2(
				function (_v0, obj) {
					var k = _v0.a;
					var v = _v0.b;
					return A3(_Json_addField, k, v, obj);
				}),
			_Json_emptyObject(0),
			pairs));
};
var $author$project$Api$createApiToken = F3(
	function (sessionToken, name, toMsg) {
		return $elm$http$Http$request(
			{
				E: $elm$http$Http$jsonBody(
					$elm$json$Json$Encode$object(
						_List_fromArray(
							[
								_Utils_Tuple2(
								'name',
								$elm$json$Json$Encode$string(name))
							]))),
				a: A2($author$project$Api$expectJsonWithError, toMsg, $author$project$Types$createdApiTokenDecoder),
				S: _List_fromArray(
					[
						$author$project$Api$authHeader(sessionToken)
					]),
				U: 'POST',
				Z: $elm$core$Maybe$Nothing,
				_: $elm$core$Maybe$Nothing,
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['tokens']),
					_List_Nil)
			});
	});
var $author$project$Api$deleteSeed = F3(
	function (sessionToken, name, toMsg) {
		return $elm$http$Http$request(
			{
				E: $elm$http$Http$emptyBody,
				a: A2(
					$author$project$Api$expectJsonWithError,
					toMsg,
					$elm$json$Json$Decode$succeed(name)),
				S: _List_fromArray(
					[
						$author$project$Api$authHeader(sessionToken)
					]),
				U: 'DELETE',
				Z: $elm$core$Maybe$Nothing,
				_: $elm$core$Maybe$Nothing,
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['seeds', name]),
					_List_Nil)
			});
	});
var $author$project$Types$VersionDiffDoc = function (schema) {
	return function (seed) {
		return function (from_version) {
			return function (to_version) {
				return function (upgrade_safe) {
					return function (risk_reasons) {
						return function (capability_diff) {
							return function (contract_diff) {
								return function (dependency_diff) {
									return function (metadata_diff) {
										return {cu: capability_diff, cH: contract_diff, cX: dependency_diff, dt: from_version, dN: metadata_diff, ey: risk_reasons, eC: schema, aO: seed, e6: to_version, ft: upgrade_safe};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$CapabilityDiff = function (capability_escalated) {
	return function (transitive_capability_escalated) {
		return function (from_pure_confined) {
			return function (to_pure_confined) {
				return function (from_transitive_pure_confined) {
					return function (to_transitive_pure_confined) {
						return function (added_unconfined_fns) {
							return function (removed_unconfined_fns) {
								return function (unconfined_delta) {
									return function (unsafe_delta) {
										return function (extern_delta) {
											return function (foreign_files_delta) {
												return {cc: added_unconfined_fns, cv: capability_escalated, df: extern_delta, dl: foreign_files_delta, $7: from_pure_confined, dr: from_transitive_pure_confined, et: removed_unconfined_fns, e1: to_pure_confined, e4: to_transitive_pure_confined, fi: transitive_capability_escalated, fm: unconfined_delta, fr: unsafe_delta};
											};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$diffFnNameListDecoder = $elm$json$Json$Decode$list(
	$elm$json$Json$Decode$oneOf(
		_List_fromArray(
			[
				A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
				$elm$json$Json$Decode$string
			])));
var $author$project$Types$capabilityDiffDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'foreign_files_delta', $elm$json$Json$Decode$int),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'extern_delta', $elm$json$Json$Decode$int),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'unsafe_delta', $elm$json$Json$Decode$int),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'unconfined_delta', $elm$json$Json$Decode$int),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'removed_unconfined_fns', $author$project$Types$diffFnNameListDecoder),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'added_unconfined_fns', $author$project$Types$diffFnNameListDecoder),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'to_transitive_pure_confined', $elm$json$Json$Decode$bool),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'from_transitive_pure_confined', $elm$json$Json$Decode$bool),
								A2(
									$author$project$Types$andMap,
									A2($elm$json$Json$Decode$field, 'to_pure_confined', $elm$json$Json$Decode$bool),
									A2(
										$author$project$Types$andMap,
										A2($elm$json$Json$Decode$field, 'from_pure_confined', $elm$json$Json$Decode$bool),
										A2(
											$author$project$Types$andMap,
											A2($elm$json$Json$Decode$field, 'transitive_capability_escalated', $elm$json$Json$Decode$bool),
											A2(
												$author$project$Types$andMap,
												A2($elm$json$Json$Decode$field, 'capability_escalated', $elm$json$Json$Decode$bool),
												$elm$json$Json$Decode$succeed($author$project$Types$CapabilityDiff)))))))))))));
var $author$project$Types$ContractDiff = F6(
	function (contracts_weakened, added_functions, removed_functions, weakened_functions, strengthened_functions, unchanged_functions) {
		return {cb: added_functions, cJ: contracts_weakened, es: removed_functions, eX: strengthened_functions, fl: unchanged_functions, fE: weakened_functions};
	});
var $author$project$Types$FnContractChange = F2(
	function (name, reasons) {
		return {bs: name, el: reasons};
	});
var $author$project$Types$diffFnContractChangeDecoder = A2(
	$author$project$Types$andMap,
	A2(
		$elm$json$Json$Decode$field,
		'reasons',
		$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
		$elm$json$Json$Decode$succeed($author$project$Types$FnContractChange)));
var $author$project$Types$contractDiffDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'unchanged_functions', $elm$json$Json$Decode$int),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'strengthened_functions',
			$elm$json$Json$Decode$list($author$project$Types$diffFnContractChangeDecoder)),
		A2(
			$author$project$Types$andMap,
			A2(
				$elm$json$Json$Decode$field,
				'weakened_functions',
				$elm$json$Json$Decode$list($author$project$Types$diffFnContractChangeDecoder)),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'removed_functions', $author$project$Types$diffFnNameListDecoder),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'added_functions', $author$project$Types$diffFnNameListDecoder),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'contracts_weakened', $elm$json$Json$Decode$bool),
						$elm$json$Json$Decode$succeed($author$project$Types$ContractDiff)))))));
var $author$project$Types$DepDiff = F3(
	function (added, removed, changed) {
		return {ca: added, cz: changed, er: removed};
	});
var $author$project$Types$DepChange = F3(
	function (name, from_req, to_req) {
		return {dq: from_req, bs: name, e3: to_req};
	});
var $author$project$Types$diffDepChangeDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'to_req', $elm$json$Json$Decode$string),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'from_req', $elm$json$Json$Decode$string),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
			$elm$json$Json$Decode$succeed($author$project$Types$DepChange))));
var $author$project$Types$DepEntry = F2(
	function (name, version_req) {
		return {bs: name, b1: version_req};
	});
var $author$project$Types$diffDepEntryDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'version_req', $elm$json$Json$Decode$string),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'name', $elm$json$Json$Decode$string),
		$elm$json$Json$Decode$succeed($author$project$Types$DepEntry)));
var $author$project$Types$depDiffDecoder = A2(
	$author$project$Types$andMap,
	A2(
		$elm$json$Json$Decode$field,
		'changed',
		$elm$json$Json$Decode$list($author$project$Types$diffDepChangeDecoder)),
	A2(
		$author$project$Types$andMap,
		A2(
			$elm$json$Json$Decode$field,
			'removed',
			$elm$json$Json$Decode$list($author$project$Types$diffDepEntryDecoder)),
		A2(
			$author$project$Types$andMap,
			A2(
				$elm$json$Json$Decode$field,
				'added',
				$elm$json$Json$Decode$list($author$project$Types$diffDepEntryDecoder)),
			$elm$json$Json$Decode$succeed($author$project$Types$DepDiff))));
var $author$project$Types$MetadataDiff = function (from_verification_status) {
	return function (to_verification_status) {
		return function (verification_regressed) {
			return function (from_couplet_status) {
				return function (to_couplet_status) {
					return function (from_rattle_guard_status) {
						return function (to_rattle_guard_status) {
							return function (from_license) {
								return function (to_license) {
									return function (license_changed) {
										return function (size_bytes_delta) {
											return {dm: from_couplet_status, dn: from_license, dp: from_rattle_guard_status, ds: from_verification_status, dI: license_changed, eK: size_bytes_delta, e$: to_couplet_status, e0: to_license, e2: to_rattle_guard_status, e5: to_verification_status, fx: verification_regressed};
										};
									};
								};
							};
						};
					};
				};
			};
		};
	};
};
var $author$project$Types$metadataDiffDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'size_bytes_delta', $elm$json$Json$Decode$int),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'license_changed', $elm$json$Json$Decode$bool),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'to_license', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'from_license', $elm$json$Json$Decode$string),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'to_rattle_guard_status', $elm$json$Json$Decode$string),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'from_rattle_guard_status', $elm$json$Json$Decode$string),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'to_couplet_status', $elm$json$Json$Decode$string),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'from_couplet_status', $elm$json$Json$Decode$string),
								A2(
									$author$project$Types$andMap,
									A2($elm$json$Json$Decode$field, 'verification_regressed', $elm$json$Json$Decode$bool),
									A2(
										$author$project$Types$andMap,
										A2($elm$json$Json$Decode$field, 'to_verification_status', $elm$json$Json$Decode$string),
										A2(
											$author$project$Types$andMap,
											A2($elm$json$Json$Decode$field, 'from_verification_status', $elm$json$Json$Decode$string),
											$elm$json$Json$Decode$succeed($author$project$Types$MetadataDiff))))))))))));
var $author$project$Types$versionDiffDocDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'metadata_diff', $author$project$Types$metadataDiffDecoder),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'dependency_diff', $author$project$Types$depDiffDecoder),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'contract_diff', $author$project$Types$contractDiffDecoder),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'capability_diff', $author$project$Types$capabilityDiffDecoder),
				A2(
					$author$project$Types$andMap,
					A2(
						$elm$json$Json$Decode$field,
						'risk_reasons',
						$elm$json$Json$Decode$list($elm$json$Json$Decode$string)),
					A2(
						$author$project$Types$andMap,
						A2($elm$json$Json$Decode$field, 'upgrade_safe', $elm$json$Json$Decode$bool),
						A2(
							$author$project$Types$andMap,
							A2($elm$json$Json$Decode$field, 'to_version', $elm$json$Json$Decode$string),
							A2(
								$author$project$Types$andMap,
								A2($elm$json$Json$Decode$field, 'from_version', $elm$json$Json$Decode$string),
								A2(
									$author$project$Types$andMap,
									A2($elm$json$Json$Decode$field, 'seed', $elm$json$Json$Decode$string),
									A2(
										$author$project$Types$andMap,
										A2($elm$json$Json$Decode$field, 'schema', $elm$json$Json$Decode$string),
										$elm$json$Json$Decode$succeed($author$project$Types$VersionDiffDoc)))))))))));
var $author$project$Api$fetchVersionDiff = F4(
	function (name, fromVersion, toVersion, toMsg) {
		return $elm$http$Http$get(
			{
				a: A2($elm$http$Http$expectJson, toMsg, $author$project$Types$versionDiffDocDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['seeds', name, 'diff']),
					_List_fromArray(
						[
							A2($elm$url$Url$Builder$string, 'from', fromVersion),
							A2($elm$url$Url$Builder$string, 'to', toVersion)
						]))
			});
	});
var $elm$core$Basics$ge = _Utils_ge;
var $author$project$Main$httpErrorToString = function (err) {
	switch (err.$) {
		case 0:
			var url = err.a;
			return 'Bad URL: ' + url;
		case 1:
			return 'Request timed out.';
		case 2:
			return 'Network error. Please try again.';
		case 3:
			var status = err.a;
			return 'Request failed (HTTP ' + ($elm$core$String$fromInt(status) + ').');
		default:
			var body = err.a;
			return 'Invalid response: ' + body;
	}
};
var $elm$core$List$isEmpty = function (xs) {
	if (!xs.b) {
		return true;
	} else {
		return false;
	}
};
var $elm$browser$Browser$Navigation$load = _Browser_load;
var $author$project$Types$AuthResponse = F2(
	function (user, session_token) {
		return {eF: session_token, fu: user};
	});
var $author$project$Types$UserPublic = F5(
	function (id, username, email, is_admin, created_at) {
		return {P: created_at, a7: email, T: id, bk: is_admin, bZ: username};
	});
var $author$project$Types$userPublicDecoder = A2(
	$author$project$Types$andMap,
	A2($elm$json$Json$Decode$field, 'created_at', $elm$json$Json$Decode$string),
	A2(
		$author$project$Types$andMap,
		A2($elm$json$Json$Decode$field, 'is_admin', $elm$json$Json$Decode$bool),
		A2(
			$author$project$Types$andMap,
			A2($elm$json$Json$Decode$field, 'email', $elm$json$Json$Decode$string),
			A2(
				$author$project$Types$andMap,
				A2($elm$json$Json$Decode$field, 'username', $elm$json$Json$Decode$string),
				A2(
					$author$project$Types$andMap,
					A2($elm$json$Json$Decode$field, 'id', $elm$json$Json$Decode$int),
					$elm$json$Json$Decode$succeed($author$project$Types$UserPublic))))));
var $author$project$Types$authResponseDecoder = A3(
	$elm$json$Json$Decode$map2,
	$author$project$Types$AuthResponse,
	A2($elm$json$Json$Decode$field, 'user', $author$project$Types$userPublicDecoder),
	A2($elm$json$Json$Decode$field, 'session_token', $elm$json$Json$Decode$string));
var $elm$http$Http$post = function (r) {
	return $elm$http$Http$request(
		{E: r.E, a: r.a, S: _List_Nil, U: 'POST', Z: $elm$core$Maybe$Nothing, _: $elm$core$Maybe$Nothing, b: r.b});
};
var $author$project$Api$loginUser = F3(
	function (identifier, password, toMsg) {
		return $elm$http$Http$post(
			{
				E: $elm$http$Http$jsonBody(
					$elm$json$Json$Encode$object(
						_List_fromArray(
							[
								_Utils_Tuple2(
								'identifier',
								$elm$json$Json$Encode$string(identifier)),
								_Utils_Tuple2(
								'password',
								$elm$json$Json$Encode$string(password))
							]))),
				a: A2($author$project$Api$expectJsonWithError, toMsg, $author$project$Types$authResponseDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['auth', 'login']),
					_List_Nil)
			});
	});
var $elm$http$Http$expectBytesResponse = F2(
	function (toMsg, toResult) {
		return A3(
			_Http_expect,
			'arraybuffer',
			_Http_toDataView,
			A2($elm$core$Basics$composeR, toResult, toMsg));
	});
var $elm$http$Http$expectWhatever = function (toMsg) {
	return A2(
		$elm$http$Http$expectBytesResponse,
		toMsg,
		$elm$http$Http$resolve(
			function (_v0) {
				return $elm$core$Result$Ok(0);
			}));
};
var $author$project$Api$logoutUser = F2(
	function (sessionToken, toMsg) {
		return $elm$http$Http$request(
			{
				E: $elm$http$Http$emptyBody,
				a: $elm$http$Http$expectWhatever(toMsg),
				S: _List_fromArray(
					[
						$author$project$Api$authHeader(sessionToken)
					]),
				U: 'POST',
				Z: $elm$core$Maybe$Nothing,
				_: $elm$core$Maybe$Nothing,
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['auth', 'logout']),
					_List_Nil)
			});
	});
var $elm$core$Basics$neq = _Utils_notEqual;
var $elm$browser$Browser$Navigation$pushUrl = _Browser_pushUrl;
var $author$project$Api$registerUser = F4(
	function (username, email, password, toMsg) {
		return $elm$http$Http$post(
			{
				E: $elm$http$Http$jsonBody(
					$elm$json$Json$Encode$object(
						_List_fromArray(
							[
								_Utils_Tuple2(
								'username',
								$elm$json$Json$Encode$string(username)),
								_Utils_Tuple2(
								'email',
								$elm$json$Json$Encode$string(email)),
								_Utils_Tuple2(
								'password',
								$elm$json$Json$Encode$string(password))
							]))),
				a: A2($author$project$Api$expectJsonWithError, toMsg, $author$project$Types$authResponseDecoder),
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						['auth', 'register']),
					_List_Nil)
			});
	});
var $elm$browser$Browser$Navigation$replaceUrl = _Browser_replaceUrl;
var $author$project$Api$revokeApiToken = F3(
	function (sessionToken, id, toMsg) {
		return $elm$http$Http$request(
			{
				E: $elm$http$Http$emptyBody,
				a: A2(
					$author$project$Api$expectJsonWithError,
					toMsg,
					$elm$json$Json$Decode$succeed(id)),
				S: _List_fromArray(
					[
						$author$project$Api$authHeader(sessionToken)
					]),
				U: 'DELETE',
				Z: $elm$core$Maybe$Nothing,
				_: $elm$core$Maybe$Nothing,
				b: A2(
					$author$project$Api$apiUrl,
					_List_fromArray(
						[
							'tokens',
							$elm$core$String$fromInt(id)
						]),
					_List_Nil)
			});
	});
var $author$project$Views$routeToHash = function (r) {
	switch (r.$) {
		case 0:
			return '/';
		case 1:
			return '/seeds';
		case 2:
			return '/rankings';
		case 3:
			return '/benchmarks';
		case 4:
			return '/programs';
		case 5:
			return '/roots';
		case 11:
			return '/crater';
		case 12:
			return '/gold';
		case 6:
			var n = r.a;
			return '/seeds/' + n;
		case 7:
			return '/toolchains';
		case 8:
			return '/log';
		case 9:
			return '/docs';
		case 10:
			return '/tokens';
		case 13:
			return '/advisories';
		default:
			var pkgs = r.a;
			return $author$project$Views$builderShareHash(pkgs);
	}
};
var $author$project$Main$saveSession = _Platform_outgoingPort('saveSession', $elm$json$Json$Encode$string);
var $elm$url$Url$addPort = F2(
	function (maybePort, starter) {
		if (maybePort.$ === 1) {
			return starter;
		} else {
			var port_ = maybePort.a;
			return starter + (':' + $elm$core$String$fromInt(port_));
		}
	});
var $elm$url$Url$addPrefixed = F3(
	function (prefix, maybeSegment, starter) {
		if (maybeSegment.$ === 1) {
			return starter;
		} else {
			var segment = maybeSegment.a;
			return _Utils_ap(
				starter,
				_Utils_ap(prefix, segment));
		}
	});
var $elm$url$Url$toString = function (url) {
	var http = function () {
		var _v0 = url.bC;
		if (!_v0) {
			return 'http://';
		} else {
			return 'https://';
		}
	}();
	return A3(
		$elm$url$Url$addPrefixed,
		'#',
		url.ba,
		A3(
			$elm$url$Url$addPrefixed,
			'?',
			url.e,
			_Utils_ap(
				A2(
					$elm$url$Url$addPort,
					url.by,
					_Utils_ap(http, url.dB)),
				url.p)));
};
var $author$project$Main$readyUpdate = F3(
	function (key, msg, data) {
		switch (msg.$) {
			case 0:
				return _Utils_Tuple2(
					A2($author$project$Types$Ready, key, data),
					$elm$core$Platform$Cmd$none);
			case 25:
				var url = msg.a;
				var route = $author$project$Main$parseRoute(url);
				var nextTab = $author$project$Main$currentTab(url);
				var nextSort = _Utils_eq(route, $author$project$Types$Rankings) ? 1 : data.r;
				var keepBuilderQuery = function () {
					var _v5 = _Utils_Tuple2(data.j, route);
					if ((_v5.a.$ === 14) && (_v5.b.$ === 14)) {
						return data.ad;
					} else {
						return '';
					}
				}();
				var _v1 = function () {
					var _v2 = _Utils_Tuple2(
						A2($author$project$Main$paramValueOf, url, 'from'),
						A2($author$project$Main$paramValueOf, url, 'to'));
					if ((_v2.a === '') && (_v2.b === '')) {
						return _Utils_Tuple2('', '');
					} else {
						var pair = _v2;
						return pair;
					}
				}();
				var nextDiffFrom = _v1.a;
				var nextDiffTo = _v1.b;
				var versionDiffInit = function () {
					if (nextTab === 4) {
						return ($elm$core$String$isEmpty(nextDiffFrom) || $elm$core$String$isEmpty(nextDiffTo)) ? $author$project$Types$DiffIdle : A2($author$project$Types$DiffLoading, nextDiffFrom, nextDiffTo);
					} else {
						return $author$project$Types$DiffIdle;
					}
				}();
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{
								J: false,
								ad: keepBuilderQuery,
								at: !$elm$core$List$isEmpty(data.ap),
								s: $author$project$Main$builderSelectedFor(route),
								F: nextTab,
								t: nextDiffFrom,
								u: nextDiffTo,
								j: route,
								ah: _List_Nil,
								ai: _List_Nil,
								N: $author$project$Main$detailFor(route),
								aj: $elm$core$Maybe$Nothing,
								ak: $elm$core$Maybe$Nothing,
								r: nextSort,
								C: versionDiffInit
							})),
					$elm$core$Platform$Cmd$batch(
						_List_fromArray(
							[
								$author$project$Main$loadDetail(route),
								function () {
								switch (route.$) {
									case 1:
										return A5($author$project$Main$fetchForRoute, $author$project$Types$SeedsList, data.e, data.h, data.o, nextSort);
									case 2:
										return A5($author$project$Main$fetchForRoute, $author$project$Types$Rankings, data.e, data.h, data.o, 1);
									case 4:
										return A5($author$project$Main$fetchForRoute, $author$project$Types$Programs, data.e, data.h, data.o, nextSort);
									case 5:
										return A5($author$project$Main$fetchForRoute, $author$project$Types$Roots, data.e, data.h, data.o, nextSort);
									default:
										return $elm$core$Platform$Cmd$none;
								}
							}()
							])));
			case 26:
				var request = msg.a;
				if (!request.$) {
					var url = request.a;
					return (A2($elm$core$String$startsWith, '/api/', url.p) || (A2($elm$core$String$startsWith, '/docs/', url.p) || ((url.p === '/why') || ((url.p === '/compare') || ((url.p === '/llms.txt') || ((url.p === '/skill.md') || ((url.p === '/robots.txt') || ((url.p === '/sitemap.xml') || ((url.p === '/mcp') || ((url.p === '/install.sh') || (url.p === '/discord'))))))))))) ? _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$browser$Browser$Navigation$load(
							$elm$url$Url$toString(url))) : _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						A2(
							$elm$browser$Browser$Navigation$pushUrl,
							key,
							$elm$url$Url$toString(url)));
				} else {
					var url = request.a;
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$browser$Browser$Navigation$load(url));
				}
			case 22:
				var route = msg.a;
				var nextSort = _Utils_eq(route, $author$project$Types$Rankings) ? 1 : data.r;
				var keepQuery = function () {
					switch (route.$) {
						case 1:
							return data.e;
						case 2:
							return data.e;
						case 4:
							return data.e;
						case 5:
							return data.e;
						default:
							return '';
					}
				}();
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{
								J: false,
								ad: '',
								at: !$elm$core$List$isEmpty(data.ap),
								s: $author$project$Main$builderSelectedFor(route),
								F: 0,
								o: $elm$core$Maybe$Nothing,
								e: keepQuery,
								j: route,
								ah: _List_Nil,
								ai: _List_Nil,
								N: $author$project$Main$detailFor(route),
								aj: $elm$core$Maybe$Nothing,
								ak: $elm$core$Maybe$Nothing,
								r: nextSort
							})),
					$elm$core$Platform$Cmd$batch(
						_List_fromArray(
							[
								$author$project$Main$loadDetail(route),
								A2(
								$elm$browser$Browser$Navigation$pushUrl,
								key,
								$author$project$Views$routeToHash(route)),
								function () {
								switch (route.$) {
									case 1:
										return A5($author$project$Main$fetchForRoute, $author$project$Types$SeedsList, keepQuery, data.h, $elm$core$Maybe$Nothing, nextSort);
									case 2:
										return A5($author$project$Main$fetchForRoute, $author$project$Types$Rankings, keepQuery, data.h, $elm$core$Maybe$Nothing, 1);
									case 4:
										return A5($author$project$Main$fetchForRoute, $author$project$Types$Programs, keepQuery, data.h, $elm$core$Maybe$Nothing, nextSort);
									case 5:
										return A5($author$project$Main$fetchForRoute, $author$project$Types$Roots, keepQuery, data.h, $elm$core$Maybe$Nothing, nextSort);
									default:
										return $elm$core$Platform$Cmd$none;
								}
							}()
							])));
			case 18:
				var targetRoute = msg.a;
				var kw = msg.b;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{
								o: $elm$core$Maybe$Just(kw),
								e: '',
								j: targetRoute
							})),
					$elm$core$Platform$Cmd$batch(
						_List_fromArray(
							[
								A2(
								$elm$browser$Browser$Navigation$pushUrl,
								key,
								$author$project$Views$routeToHash(targetRoute)),
								A5(
								$author$project$Main$fetchForRoute,
								targetRoute,
								'',
								data.h,
								$elm$core$Maybe$Just(kw),
								data.r)
							])));
			case 1:
				if (!msg.a.$) {
					var health = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{bi: health})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 2:
				if (!msg.a.$) {
					var resp = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{ap: resp.az, at: true})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 3:
				if (!msg.a.$) {
					var resp = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{az: resp.az, bK: resp.e8})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 4:
				if (!msg.a.$) {
					var detail = msg.a.a;
					var versions = $elm$core$List$reverse(detail.b2);
					var _v9 = function () {
						if (versions.b && versions.b.b) {
							var latest = versions.a;
							var _v11 = versions.b;
							var prev = _v11.a;
							return _Utils_Tuple2(prev.b0, latest.b0);
						} else {
							return _Utils_Tuple2('', '');
						}
					}();
					var defaultFrom = _v9.a;
					var defaultTo = _v9.b;
					var _v12 = ((!$elm$core$String$isEmpty(data.t)) && (!$elm$core$String$isEmpty(data.u))) ? _Utils_Tuple2(data.t, data.u) : _Utils_Tuple2(defaultFrom, defaultTo);
					var fromV = _v12.a;
					var toV = _v12.b;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									t: fromV,
									u: toV,
									N: $author$project$Types$Loaded(detail),
									aA: false,
									C: function () {
										var _v13 = data.F;
										if (_v13 === 4) {
											return (fromV !== '') ? A2($author$project$Types$DiffLoading, fromV, toV) : $author$project$Types$DiffIdle;
										} else {
											return $author$project$Types$DiffIdle;
										}
									}()
								})),
						function () {
							var _v14 = data.F;
							if (_v14 === 4) {
								return (fromV !== '') ? A4($author$project$Api$fetchVersionDiff, detail.bs, fromV, toV, $author$project$Types$GotVersionDiff) : $elm$core$Platform$Cmd$none;
							} else {
								return $elm$core$Platform$Cmd$none;
							}
						}());
				} else {
					var err = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									N: $author$project$Types$DetailFailed(err)
								})),
						$elm$core$Platform$Cmd$none);
				}
			case 5:
				if (!msg.a.$) {
					var iface = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									aj: $elm$core$Maybe$Just(iface)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{aj: $elm$core$Maybe$Nothing})),
						$elm$core$Platform$Cmd$none);
				}
			case 6:
				if (!msg.a.$) {
					var resp = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{ai: resp.cp})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{ai: _List_Nil})),
						$elm$core$Platform$Cmd$none);
				}
			case 7:
				if (!msg.a.$) {
					var sc = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									ak: $elm$core$Maybe$Just(sc)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{ak: $elm$core$Maybe$Nothing})),
						$elm$core$Platform$Cmd$none);
				}
			case 8:
				if (!msg.a.$) {
					var lb = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									bp: $elm$core$Maybe$Just(lb)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 9:
				var q = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{aZ: q})),
					$elm$core$Platform$Cmd$none);
			case 10:
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{aE: !data.aE})),
					$elm$core$Platform$Cmd$none);
			case 11:
				if (!msg.a.$) {
					var resp = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{aU: resp.aU})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 12:
				if (!msg.a.$) {
					var resp = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									bX: $elm$core$Maybe$Just(resp)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 44:
				if (!msg.a.$) {
					var crater = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									a3: $elm$core$Maybe$Just(crater)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 45:
				if (!msg.a.$) {
					var gold = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									bd: $elm$core$Maybe$Just(gold)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 50:
				if (!msg.a.$) {
					var advs = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									aB: $author$project$Types$Success(advs)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					var err = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									aB: $author$project$Types$Failure(err)
								})),
						$elm$core$Platform$Cmd$none);
				}
			case 51:
				if (!msg.a.$) {
					var advs = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									ah: A2(
										$elm$core$List$filter,
										function (a) {
											return !a.eS;
										},
										advs)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{ah: _List_Nil})),
						$elm$core$Platform$Cmd$none);
				}
			case 46:
				if (!msg.a.$) {
					var rebuilds = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									bD: $elm$core$Maybe$Just(rebuilds)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 47:
				var filter = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{a4: filter})),
					$elm$core$Platform$Cmd$none);
			case 48:
				var search = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{a5: search})),
					$elm$core$Platform$Cmd$none);
			case 49:
				var domain = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{be: domain})),
					$elm$core$Platform$Cmd$none);
			case 52:
				var q = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{ad: q})),
					$elm$core$Platform$Cmd$none);
			case 53:
				var name = msg.a;
				var nextSelected = A2($elm$core$List$member, name, data.s) ? A2(
					$elm$core$List$filter,
					function (n) {
						return !_Utils_eq(n, name);
					},
					data.s) : _Utils_ap(
					data.s,
					_List_fromArray(
						[name]));
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{J: false, s: nextSelected})),
					A2(
						$elm$browser$Browser$Navigation$replaceUrl,
						key,
						$author$project$Views$builderShareHash(nextSelected)));
			case 54:
				var pkgs = msg.a;
				var merged = $author$project$Main$uniqueKeepOrder(
					_Utils_ap(data.s, pkgs));
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{J: false, s: merged})),
					A2(
						$elm$browser$Browser$Navigation$replaceUrl,
						key,
						$author$project$Views$builderShareHash(merged)));
			case 55:
				var tab = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{a1: tab})),
					$elm$core$Platform$Cmd$none);
			case 56:
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{J: false, s: _List_Nil})),
					A2(
						$elm$browser$Browser$Navigation$replaceUrl,
						key,
						$author$project$Views$builderShareHash(_List_Nil)));
			case 57:
				var shareUrl = 'https://maraca.dev/#' + $author$project$Views$builderShareHash(data.s);
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{J: true})),
					$author$project$Main$copyToClipboard(shareUrl));
			case 13:
				var q = msg.a;
				var targetRoute = function () {
					var _v15 = data.j;
					switch (_v15.$) {
						case 5:
							return $author$project$Types$Roots;
						case 4:
							return $author$project$Types$Programs;
						case 2:
							return $author$project$Types$Rankings;
						case 1:
							return $author$project$Types$SeedsList;
						default:
							return $elm$core$String$isEmpty(
								$elm$core$String$trim(q)) ? data.j : $author$project$Types$SeedsList;
					}
				}();
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{e: q, j: targetRoute, A: data.A + 1})),
					$elm$core$Platform$Cmd$batch(
						_List_fromArray(
							[
								(!_Utils_eq(targetRoute, data.j)) ? A2(
								$elm$browser$Browser$Navigation$pushUrl,
								key,
								$author$project$Views$routeToHash(targetRoute)) : $elm$core$Platform$Cmd$none,
								A5($author$project$Main$fetchForRoute, targetRoute, q, data.h, data.o, data.r)
							])));
			case 14:
				var targetRoute = function () {
					var _v16 = data.j;
					switch (_v16.$) {
						case 5:
							return $author$project$Types$Roots;
						case 4:
							return $author$project$Types$Programs;
						default:
							return $author$project$Types$SeedsList;
					}
				}();
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{j: targetRoute})),
					$elm$core$Platform$Cmd$batch(
						_List_fromArray(
							[
								A2(
								$elm$browser$Browser$Navigation$pushUrl,
								key,
								$author$project$Views$routeToHash(targetRoute)),
								A5($author$project$Main$fetchForRoute, targetRoute, data.e, data.h, data.o, data.r)
							])));
			case 15:
				var v = !data.h;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{A: data.A + 1, h: v})),
					A5($author$project$Main$fetchForRoute, data.j, data.e, v, data.o, data.r));
			case 16:
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{aV: !data.aV})),
					$elm$core$Platform$Cmd$none);
			case 17:
				var kw = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{o: kw, A: data.A + 1})),
					A5($author$project$Main$fetchForRoute, data.j, data.e, data.h, kw, data.r));
			case 19:
				var s = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{A: data.A + 1, r: s})),
					A5($author$project$Main$fetchForRoute, data.j, data.e, data.h, data.o, s));
			case 20:
				var tab = msg.a;
				var shouldAutoFetch = function () {
					var _v19 = _Utils_Tuple2(tab, data.N);
					if ((_v19.a === 4) && (_v19.b.$ === 3)) {
						var _v20 = _v19.a;
						var detail = _v19.b.a;
						return ($elm$core$List$length(detail.b2) >= 2) && (_Utils_eq(data.C, $author$project$Types$DiffIdle) && ((data.t !== '') && (data.u !== '')));
					} else {
						return false;
					}
				}();
				var _v17 = function () {
					var _v18 = _Utils_Tuple2(shouldAutoFetch, data.N);
					if (_v18.a && (_v18.b.$ === 3)) {
						var detail = _v18.b.a;
						return _Utils_Tuple2(
							A2($author$project$Types$DiffLoading, data.t, data.u),
							A4($author$project$Api$fetchVersionDiff, detail.bs, data.t, data.u, $author$project$Types$GotVersionDiff));
					} else {
						return _Utils_Tuple2(data.C, $elm$core$Platform$Cmd$none);
					}
				}();
				var nextDiffState = _v17.a;
				var autoDiffCmd = _v17.b;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{F: tab, C: nextDiffState})),
					autoDiffCmd);
			case 21:
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{aA: !data.aA})),
					$elm$core$Platform$Cmd$none);
			case 58:
				var v = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{t: v})),
					$elm$core$Platform$Cmd$none);
			case 59:
				var v = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{u: v})),
					$elm$core$Platform$Cmd$none);
			case 60:
				var seedName = msg.a;
				var fromV = msg.b;
				var toV = msg.c;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{
								F: 4,
								t: fromV,
								u: toV,
								C: A2($author$project$Types$DiffLoading, fromV, toV)
							})),
					A4($author$project$Api$fetchVersionDiff, seedName, fromV, toV, $author$project$Types$GotVersionDiff));
			case 61:
				if (!msg.a.$) {
					var diffDoc = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									C: $author$project$Types$DiffLoaded(diffDoc)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					var err = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									C: $author$project$Types$DiffFailed(
										$author$project$Main$httpErrorToString(err))
								})),
						$elm$core$Platform$Cmd$none);
				}
			case 23:
				var cmd = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{
								a2: $elm$core$Maybe$Just(cmd)
							})),
					$author$project$Main$copyToClipboard(cmd));
			case 24:
				return _Utils_Tuple2(
					A2($author$project$Types$Ready, key, data),
					$elm$core$Platform$Cmd$none);
			case 27:
				var tab = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{ab: $elm$core$Maybe$Nothing, aD: tab})),
					$elm$core$Platform$Cmd$none);
			case 28:
				var s = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{as: s})),
					$elm$core$Platform$Cmd$none);
			case 29:
				var s = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{aC: s})),
					$elm$core$Platform$Cmd$none);
			case 30:
				var s = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{ac: s})),
					$elm$core$Platform$Cmd$none);
			case 31:
				var cmd = function () {
					var _v21 = data.aD;
					if (!_v21) {
						return A3($author$project$Api$loginUser, data.as, data.ac, $author$project$Types$GotAuthResult);
					} else {
						return A4($author$project$Api$registerUser, data.as, data.aC, data.ac, $author$project$Types$GotAuthResult);
					}
				}();
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{ar: true, ab: $elm$core$Maybe$Nothing})),
					cmd);
			case 32:
				if (!msg.a.$) {
					var resp = msg.a.a;
					var tok = resp.eF;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									ar: false,
									ab: $elm$core$Maybe$Nothing,
									ac: '',
									au: $elm$core$Maybe$Nothing,
									q: $elm$core$Maybe$Just(tok)
								})),
						$elm$core$Platform$Cmd$batch(
							_List_fromArray(
								[
									$author$project$Main$saveSession(tok),
									A2($author$project$Api$fetchMe, tok, $author$project$Types$GotMe),
									A2($author$project$Api$fetchTokens, tok, $author$project$Types$GotTokens)
								])));
				} else {
					var err = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									ar: false,
									ab: $elm$core$Maybe$Just(err)
								})),
						$elm$core$Platform$Cmd$none);
				}
			case 33:
				if (!msg.a.$) {
					var profile = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									av: $elm$core$Maybe$Just(profile)
								})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{aq: _List_Nil, av: $elm$core$Maybe$Nothing, q: $elm$core$Maybe$Nothing})),
						$author$project$Main$saveSession(''));
				}
			case 34:
				var logoutCmd = function () {
					var _v22 = data.q;
					if (!_v22.$) {
						var tok = _v22.a;
						return A2($author$project$Api$logoutUser, tok, $author$project$Types$GotLogout);
					} else {
						return $elm$core$Platform$Cmd$none;
					}
				}();
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{aq: _List_Nil, au: $elm$core$Maybe$Nothing, av: $elm$core$Maybe$Nothing, q: $elm$core$Maybe$Nothing, l: $elm$core$Maybe$Nothing})),
					$elm$core$Platform$Cmd$batch(
						_List_fromArray(
							[
								$author$project$Main$saveSession(''),
								logoutCmd
							])));
			case 35:
				return _Utils_Tuple2(
					A2($author$project$Types$Ready, key, data),
					$elm$core$Platform$Cmd$none);
			case 36:
				if (!msg.a.$) {
					var toks = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{aq: toks})),
						$elm$core$Platform$Cmd$none);
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 37:
				var s = msg.a;
				return _Utils_Tuple2(
					A2(
						$author$project$Types$Ready,
						key,
						_Utils_update(
							data,
							{af: s})),
					$elm$core$Platform$Cmd$none);
			case 38:
				var _v23 = data.q;
				if (!_v23.$) {
					var tok = _v23.a;
					return $elm$core$String$isEmpty(
						$elm$core$String$trim(data.af)) ? _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									l: $elm$core$Maybe$Just('Please enter a name for this token (e.g. laptop or ci).')
								})),
						$elm$core$Platform$Cmd$none) : _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{y: true, l: $elm$core$Maybe$Nothing})),
						A3(
							$author$project$Api$createApiToken,
							tok,
							$elm$core$String$trim(data.af),
							$author$project$Types$GotCreatedToken));
				} else {
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									l: $elm$core$Maybe$Just('Please sign in first.')
								})),
						$elm$core$Platform$Cmd$none);
				}
			case 39:
				if (!msg.a.$) {
					var created = msg.a.a;
					var refreshCmd = function () {
						var _v24 = data.q;
						if (!_v24.$) {
							var tok = _v24.a;
							return $elm$core$Platform$Cmd$batch(
								_List_fromArray(
									[
										A2($author$project$Api$fetchTokens, tok, $author$project$Types$GotTokens),
										A2($author$project$Api$fetchMe, tok, $author$project$Types$GotMe)
									]));
						} else {
							return $elm$core$Platform$Cmd$none;
						}
					}();
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									au: $elm$core$Maybe$Just(created),
									af: '',
									y: false,
									l: $elm$core$Maybe$Nothing
								})),
						refreshCmd);
				} else {
					var err = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									y: false,
									l: $elm$core$Maybe$Just(err)
								})),
						$elm$core$Platform$Cmd$none);
				}
			case 40:
				var id = msg.a;
				var _v25 = data.q;
				if (!_v25.$) {
					var tok = _v25.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{y: true, l: $elm$core$Maybe$Nothing})),
						A3($author$project$Api$revokeApiToken, tok, id, $author$project$Types$GotRevokeToken));
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			case 41:
				if (!msg.a.$) {
					var refreshCmd = function () {
						var _v26 = data.q;
						if (!_v26.$) {
							var tok = _v26.a;
							return $elm$core$Platform$Cmd$batch(
								_List_fromArray(
									[
										A2($author$project$Api$fetchTokens, tok, $author$project$Types$GotTokens),
										A2($author$project$Api$fetchMe, tok, $author$project$Types$GotMe)
									]));
						} else {
							return $elm$core$Platform$Cmd$none;
						}
					}();
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{y: false, l: $elm$core$Maybe$Nothing})),
						refreshCmd);
				} else {
					var err = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									y: false,
									l: $elm$core$Maybe$Just(err)
								})),
						$elm$core$Platform$Cmd$none);
				}
			case 42:
				var seedName = msg.a;
				var _v27 = data.q;
				if (!_v27.$) {
					var tok = _v27.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{y: true, l: $elm$core$Maybe$Nothing})),
						A3($author$project$Api$deleteSeed, tok, seedName, $author$project$Types$GotDeleteSeed));
				} else {
					return _Utils_Tuple2(
						A2($author$project$Types$Ready, key, data),
						$elm$core$Platform$Cmd$none);
				}
			default:
				if (!msg.a.$) {
					var refreshCmd = function () {
						var _v28 = data.q;
						if (!_v28.$) {
							var tok = _v28.a;
							return $elm$core$Platform$Cmd$batch(
								_List_fromArray(
									[
										A2($author$project$Api$fetchMe, tok, $author$project$Types$GotMe),
										$author$project$Api$fetchHealth($author$project$Types$GotHealth),
										A6($author$project$Api$fetchSeeds, '', false, $elm$core$Maybe$Nothing, $elm$core$Maybe$Nothing, 0, $author$project$Types$GotAllPackages)
									]));
						} else {
							return $elm$core$Platform$Cmd$none;
						}
					}();
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{y: false, l: $elm$core$Maybe$Nothing})),
						refreshCmd);
				} else {
					var err = msg.a.a;
					return _Utils_Tuple2(
						A2(
							$author$project$Types$Ready,
							key,
							_Utils_update(
								data,
								{
									y: false,
									l: $elm$core$Maybe$Just(err)
								})),
						$elm$core$Platform$Cmd$none);
				}
		}
	});
var $author$project$Main$update = F2(
	function (msg, model) {
		switch (model.$) {
			case 0:
				var key = model.a;
				return A3(
					$author$project$Main$readyUpdate,
					key,
					msg,
					$author$project$Main$emptyData($author$project$Types$Home));
			case 1:
				var key = model.a;
				var err = model.b;
				return _Utils_Tuple2(
					A2($author$project$Types$LoadFailed, key, err),
					$elm$core$Platform$Cmd$none);
			default:
				var key = model.a;
				var data = model.b;
				return A3($author$project$Main$readyUpdate, key, msg, data);
		}
	});
var $elm$virtual_dom$VirtualDom$text = _VirtualDom_text;
var $elm$html$Html$text = $elm$virtual_dom$VirtualDom$text;
var $elm$html$Html$Attributes$stringProperty = F2(
	function (key, string) {
		return A2(
			_VirtualDom_property,
			key,
			$elm$json$Json$Encode$string(string));
	});
var $elm$html$Html$Attributes$class = $elm$html$Html$Attributes$stringProperty('className');
var $elm$html$Html$a = _VirtualDom_node('a');
var $elm$html$Html$div = _VirtualDom_node('div');
var $elm$html$Html$Attributes$href = function (url) {
	return A2(
		$elm$html$Html$Attributes$stringProperty,
		'href',
		_VirtualDom_noJavaScriptUri(url));
};
var $elm$html$Html$span = _VirtualDom_node('span');
var $elm$html$Html$strong = _VirtualDom_node('strong');
var $elm$html$Html$Attributes$target = $elm$html$Html$Attributes$stringProperty('target');
var $author$project$Views$disclaimerBar = A2(
	$elm$html$Html$div,
	_List_fromArray(
		[
			$elm$html$Html$Attributes$class('disclaimer-bar')
		]),
	_List_fromArray(
		[
			A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('disclaimer-inner')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('disclaimer-badge')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('UNOFFICIAL · RESEARCH PREVIEW')
						])),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('disclaimer-text')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$strong,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('Independent community project — not by or affiliated with Anthropic. ')
								])),
							$elm$html$Html$text('Do not use in production: Rattle, AnTT, and Maraca are unaudited research previews with known holes. '),
							A2(
							$elm$html$Html$a,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$href('https://github.com/anthropics/rattle#security-considerations'),
									$elm$html$Html$Attributes$target('_blank')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('Security & threat model ↗')
								]))
						]))
				]))
		]));
var $author$project$Types$NavigateTo = function (a) {
	return {$: 22, a: a};
};
var $elm$html$Html$footer = _VirtualDom_node('footer');
var $elm$virtual_dom$VirtualDom$Normal = function (a) {
	return {$: 0, a: a};
};
var $elm$virtual_dom$VirtualDom$on = _VirtualDom_on;
var $elm$html$Html$Events$on = F2(
	function (event, decoder) {
		return A2(
			$elm$virtual_dom$VirtualDom$on,
			event,
			$elm$virtual_dom$VirtualDom$Normal(decoder));
	});
var $elm$html$Html$Events$onClick = function (msg) {
	return A2(
		$elm$html$Html$Events$on,
		'click',
		$elm$json$Json$Decode$succeed(msg));
};
var $elm$html$Html$Attributes$rel = _VirtualDom_attribute('rel');
var $elm$html$Html$Attributes$title = $elm$html$Html$Attributes$stringProperty('title');
var $author$project$Views$footerView = function (model) {
	return A2(
		$elm$html$Html$footer,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('site-footer')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('footer-inner')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('footer-left')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('maraca.dev')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('footer-sep')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$span,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('Unofficial community Rattle registry (not affiliated with Anthropic)')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('footer-sep')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('mono')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										$elm$core$String$fromInt(model.bi.fA) + ('/' + ($elm$core$String$fromInt(model.bi.fg) + ' proved')))
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('footer-links')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('/seeds'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$SeedsList))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Seeds')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('/programs'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$Programs))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Programs')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('/roots'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$Roots))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('AnTT Roots')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('/toolchains'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$Toolchains))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Toolchains')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('/#/builder'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo(
											$author$project$Types$BuilderRoute(_List_Nil)))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Stack Builder')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('/tokens'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$Account))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('API Tokens')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('https://discord.gg/ZqFTvpWVJ'),
										$elm$html$Html$Attributes$target('_blank')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Discord ↗')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('https://github.com/apenugon/maraca'),
										$elm$html$Html$Attributes$target('_blank')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('maraca CLI ↗')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('https://github.com/apenugon/maraca-registry'),
										$elm$html$Html$Attributes$target('_blank')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Registry Source ↗')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('https://github.com/anthropics/rattle'),
										$elm$html$Html$Attributes$target('_blank')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Rattle ↗')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('footer-star'),
										$elm$html$Html$Attributes$href('https://github.com/apenugon/maraca'),
										$elm$html$Html$Attributes$target('_blank'),
										$elm$html$Html$Attributes$rel('noopener'),
										$elm$html$Html$Attributes$title('Star maraca on GitHub')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('★ Star maraca on GitHub ↗')
									]))
							]))
					]))
			]));
};
var $elm$html$Html$main_ = _VirtualDom_node('main');
var $author$project$Views$DirPrograms = 1;
var $author$project$Views$DirRoots = 2;
var $author$project$Views$DirSeeds = 0;
var $author$project$Types$ClickDeleteSeed = function (a) {
	return {$: 42, a: a};
};
var $author$project$Types$ClickLogout = {$: 34};
var $author$project$Types$NewTokenNameChanged = function (a) {
	return {$: 37, a: a};
};
var $author$project$Types$SubmitCreateToken = {$: 38};
var $elm$html$Html$button = _VirtualDom_node('button');
var $elm$html$Html$code = _VirtualDom_node('code');
var $author$project$Types$CopyInstall = function (a) {
	return {$: 23, a: a};
};
var $elm$html$Html$Attributes$type_ = $elm$html$Html$Attributes$stringProperty('type');
var $author$project$Views$copySnippet = F2(
	function (copiedCmd, cmd) {
		var isCopied = _Utils_eq(
			copiedCmd,
			$elm$core$Maybe$Just(cmd));
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('cmd-bar')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$code,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('cmd-text')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(cmd)
						])),
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('cmd-copy'),
							$elm$html$Html$Attributes$type_('button'),
							$elm$html$Html$Events$onClick(
							$author$project$Types$CopyInstall(cmd)),
							$elm$html$Html$Attributes$title('Copy command')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							isCopied ? 'Copied' : 'Copy')
						]))
				]));
	});
var $elm$json$Json$Encode$bool = _Json_wrap;
var $elm$html$Html$Attributes$boolProperty = F2(
	function (key, bool) {
		return A2(
			_VirtualDom_property,
			key,
			$elm$json$Json$Encode$bool(bool));
	});
var $elm$html$Html$Attributes$disabled = $elm$html$Html$Attributes$boolProperty('disabled');
var $elm$html$Html$form = _VirtualDom_node('form');
var $elm$html$Html$h1 = _VirtualDom_node('h1');
var $elm$html$Html$h2 = _VirtualDom_node('h2');
var $elm$html$Html$input = _VirtualDom_node('input');
var $elm$html$Html$li = _VirtualDom_node('li');
var $elm$html$Html$Events$alwaysStop = function (x) {
	return _Utils_Tuple2(x, true);
};
var $elm$virtual_dom$VirtualDom$MayStopPropagation = function (a) {
	return {$: 1, a: a};
};
var $elm$html$Html$Events$stopPropagationOn = F2(
	function (event, decoder) {
		return A2(
			$elm$virtual_dom$VirtualDom$on,
			event,
			$elm$virtual_dom$VirtualDom$MayStopPropagation(decoder));
	});
var $elm$json$Json$Decode$at = F2(
	function (fields, decoder) {
		return A3($elm$core$List$foldr, $elm$json$Json$Decode$field, decoder, fields);
	});
var $elm$html$Html$Events$targetValue = A2(
	$elm$json$Json$Decode$at,
	_List_fromArray(
		['target', 'value']),
	$elm$json$Json$Decode$string);
var $elm$html$Html$Events$onInput = function (tagger) {
	return A2(
		$elm$html$Html$Events$stopPropagationOn,
		'input',
		A2(
			$elm$json$Json$Decode$map,
			$elm$html$Html$Events$alwaysStop,
			A2($elm$json$Json$Decode$map, tagger, $elm$html$Html$Events$targetValue)));
};
var $elm$html$Html$Events$alwaysPreventDefault = function (msg) {
	return _Utils_Tuple2(msg, true);
};
var $elm$virtual_dom$VirtualDom$MayPreventDefault = function (a) {
	return {$: 2, a: a};
};
var $elm$html$Html$Events$preventDefaultOn = F2(
	function (event, decoder) {
		return A2(
			$elm$virtual_dom$VirtualDom$on,
			event,
			$elm$virtual_dom$VirtualDom$MayPreventDefault(decoder));
	});
var $elm$html$Html$Events$onSubmit = function (msg) {
	return A2(
		$elm$html$Html$Events$preventDefaultOn,
		'submit',
		A2(
			$elm$json$Json$Decode$map,
			$elm$html$Html$Events$alwaysPreventDefault,
			$elm$json$Json$Decode$succeed(msg)));
};
var $elm$html$Html$p = _VirtualDom_node('p');
var $elm$html$Html$Attributes$placeholder = $elm$html$Html$Attributes$stringProperty('placeholder');
var $elm$html$Html$Attributes$required = $elm$html$Html$Attributes$boolProperty('required');
var $elm$virtual_dom$VirtualDom$style = _VirtualDom_style;
var $elm$html$Html$Attributes$style = $elm$virtual_dom$VirtualDom$style;
var $author$project$Types$ClickRevokeToken = function (a) {
	return {$: 40, a: a};
};
var $author$project$Views$shortTimestamp = function (ts) {
	return ($elm$core$String$length(ts) >= 16) ? (A2($elm$core$String$left, 10, ts) + (' ' + (A3($elm$core$String$slice, 11, 16, ts) + ' UTC'))) : ts;
};
var $author$project$Views$tokenRowView = function (tok) {
	var isRevoked = !_Utils_eq(tok.ew, $elm$core$Maybe$Nothing);
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class(
				'token-row' + (isRevoked ? ' token-row-revoked' : ''))
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('token-row-main')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('token-row-top')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text(tok.bs)
									])),
								A2(
								$elm$html$Html$code,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('token-prefix')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(tok.bV + '…')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('kind-pill kind-lib')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(tok.bI)
									])),
								isRevoked ? A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('proof-inline proof-warn')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Revoked')
									])) : A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('proof-inline proof-ok')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Active')
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('token-row-meta')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								'Created ' + ($author$project$Views$shortTimestamp(tok.P) + function () {
									var _v0 = tok.dF;
									if (!_v0.$) {
										var lu = _v0.a;
										return ' · Last used ' + $author$project$Views$shortTimestamp(lu);
									} else {
										return ' · Never used';
									}
								}()))
							]))
					])),
				isRevoked ? $elm$html$Html$text('') : A2(
				$elm$html$Html$button,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('btn-revoke'),
						$elm$html$Html$Attributes$type_('button'),
						$elm$html$Html$Events$onClick(
						$author$project$Types$ClickRevokeToken(tok.T))
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Revoke')
					]))
			]));
};
var $elm$html$Html$ul = _VirtualDom_node('ul');
var $elm$html$Html$Attributes$value = $elm$html$Html$Attributes$stringProperty('value');
var $author$project$Views$accountDashboardView = F2(
	function (model, user) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('container account-page')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('account-header-card')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('account-identity')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$h1,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('account-username')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('@' + user.bZ),
											user.bk ? A2(
											$elm$html$Html$span,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('kind-pill kind-root'),
													A2($elm$html$Html$Attributes$style, 'margin-left', '10px')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('admin')
												])) : $elm$html$Html$text('')
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('account-meta')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(
											user.a7 + (' · ' + ($elm$core$String$fromInt(
												$elm$core$List$length(user.az)) + (' published seed(s) · ' + ($elm$core$String$fromInt(user.b8) + ' active token(s)')))))
										]))
								])),
							A2(
							$elm$html$Html$button,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('btn-revoke'),
									$elm$html$Html$Attributes$type_('button'),
									$elm$html$Html$Events$onClick($author$project$Types$ClickLogout)
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('Sign Out')
								]))
						])),
					function () {
					var _v0 = model.au;
					if (!_v0.$) {
						var created = _v0.a;
						return A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('token-reveal-card')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('token-reveal-head')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$span,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('proof-inline proof-ok')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('New API Token Created')
												])),
											A2(
											$elm$html$Html$strong,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(' ' + created.bs)
												]))
										])),
									A2(
									$elm$html$Html$p,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('token-reveal-warn')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Copy this token now — for your security, maraca.dev only stores its SHA-256 hash and will never show the full token again.')
										])),
									A2($author$project$Views$copySnippet, model.a2, created.e7),
									A2(
									$elm$html$Html$p,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('token-reveal-sub')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Run this in your terminal to log in with maraca:')
										])),
									A2($author$project$Views$copySnippet, model.a2, 'maraca login --token ' + created.e7)
								]));
					} else {
						return $elm$html$Html$text('');
					}
				}(),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('account-grid')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('panel-card')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$h2,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('panel-title')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('API Tokens')
										])),
									A2(
									$elm$html$Html$p,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('panel-sub')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Use scoped API tokens with '),
											A2(
											$elm$html$Html$code,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text('maraca login')
												])),
											$elm$html$Html$text(' and '),
											A2(
											$elm$html$Html$code,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text('maraca publish')
												])),
											$elm$html$Html$text('.')
										])),
									function () {
									var _v1 = model.l;
									if (!_v1.$) {
										var err = _v1.a;
										return A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('auth-alert auth-alert-err')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(err)
												]));
									} else {
										return $elm$html$Html$text('');
									}
								}(),
									A2(
									$elm$html$Html$form,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('token-create-row'),
											$elm$html$Html$Events$onSubmit($author$project$Types$SubmitCreateToken)
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$input,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('form-input'),
													$elm$html$Html$Attributes$type_('text'),
													$elm$html$Html$Attributes$placeholder('Token label (e.g. laptop, nixos-dev, github-actions)'),
													$elm$html$Html$Attributes$value(model.af),
													$elm$html$Html$Events$onInput($author$project$Types$NewTokenNameChanged),
													$elm$html$Html$Attributes$required(true)
												]),
											_List_Nil),
											A2(
											$elm$html$Html$button,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('btn-gold-sm'),
													$elm$html$Html$Attributes$type_('submit'),
													$elm$html$Html$Attributes$disabled(model.y)
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(
													model.y ? 'Creating…' : 'Generate Token')
												]))
										])),
									$elm$core$List$isEmpty(model.aq) ? A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('empty-box')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('No API tokens yet. Generate one above to publish from the maraca CLI.')
										])) : A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('tokens-table')
										]),
									A2($elm$core$List$map, $author$project$Views$tokenRowView, model.aq))
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('panel-card')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$h2,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('panel-title')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Your Published Seeds')
										])),
									$elm$core$List$isEmpty(user.az) ? A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('empty-box')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('You haven\'t published any seeds yet. Create a token, run '),
											A2(
											$elm$html$Html$code,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text('maraca login')
												])),
											$elm$html$Html$text(', then '),
											A2(
											$elm$html$Html$code,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text('maraca publish')
												])),
											$elm$html$Html$text('.')
										])) : A2(
									$elm$html$Html$ul,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('owned-seeds-list')
										]),
									A2(
										$elm$core$List$map,
										function (seedName) {
											return A2(
												$elm$html$Html$li,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('owned-seed-row')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('owned-seed-link'),
																$elm$html$Html$Attributes$href('#/seeds/' + seedName),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail(seedName)))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(seedName)
															])),
														A2(
														$elm$html$Html$button,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('btn-revoke'),
																$elm$html$Html$Attributes$type_('button'),
																$elm$html$Html$Attributes$disabled(model.y),
																$elm$html$Html$Events$onClick(
																$author$project$Types$ClickDeleteSeed(seedName))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Delete')
															]))
													]));
										},
										user.az))
								]))
						]))
				]));
	});
var $author$project$Types$AuthEmailChanged = function (a) {
	return {$: 29, a: a};
};
var $author$project$Types$AuthPasswordChanged = function (a) {
	return {$: 30, a: a};
};
var $author$project$Types$AuthRegister = 1;
var $author$project$Types$AuthUsernameChanged = function (a) {
	return {$: 28, a: a};
};
var $author$project$Types$SelectAuthTab = function (a) {
	return {$: 27, a: a};
};
var $author$project$Types$SubmitAuth = {$: 31};
var $elm$html$Html$label = _VirtualDom_node('label');
var $elm$html$Html$ol = _VirtualDom_node('ol');
var $elm$html$Html$pre = _VirtualDom_node('pre');
var $author$project$Views$authPageView = function (model) {
	var isReg = model.aD === 1;
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container account-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('auth-grid')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('auth-card')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('auth-tabs')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$button,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$type_('button'),
												$elm$html$Html$Attributes$class(
												'auth-tab' + ((!isReg) ? ' auth-tab-active' : '')),
												$elm$html$Html$Events$onClick(
												$author$project$Types$SelectAuthTab(0))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Sign In')
											])),
										A2(
										$elm$html$Html$button,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$type_('button'),
												$elm$html$Html$Attributes$class(
												'auth-tab' + (isReg ? ' auth-tab-active' : '')),
												$elm$html$Html$Events$onClick(
												$author$project$Types$SelectAuthTab(1))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Create Account')
											]))
									])),
								A2(
								$elm$html$Html$h1,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('auth-title')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										isReg ? 'Create a maraca.dev account' : 'Sign in to maraca.dev')
									])),
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('auth-sub')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Generate scoped API tokens to publish formally verified Rattle seeds and AnTT roots.')
									])),
								function () {
								var _v0 = model.ab;
								if (!_v0.$) {
									var err = _v0.a;
									return A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('auth-alert auth-alert-err')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(err)
											]));
								} else {
									return $elm$html$Html$text('');
								}
							}(),
								A2(
								$elm$html$Html$form,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('auth-form'),
										$elm$html$Html$Events$onSubmit($author$project$Types$SubmitAuth)
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('form-group')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$label,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('form-label')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														isReg ? 'Username (lowercase letters, digits, - or _)' : 'Username or email')
													])),
												A2(
												$elm$html$Html$input,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('form-input'),
														$elm$html$Html$Attributes$type_('text'),
														$elm$html$Html$Attributes$placeholder(
														isReg ? 'e.g. alice' : 'alice or alice@example.com'),
														$elm$html$Html$Attributes$value(model.as),
														$elm$html$Html$Events$onInput($author$project$Types$AuthUsernameChanged),
														$elm$html$Html$Attributes$required(true)
													]),
												_List_Nil)
											])),
										isReg ? A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('form-group')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$label,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('form-label')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Email address')
													])),
												A2(
												$elm$html$Html$input,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('form-input'),
														$elm$html$Html$Attributes$type_('email'),
														$elm$html$Html$Attributes$placeholder('alice@example.com'),
														$elm$html$Html$Attributes$value(model.aC),
														$elm$html$Html$Events$onInput($author$project$Types$AuthEmailChanged),
														$elm$html$Html$Attributes$required(true)
													]),
												_List_Nil)
											])) : $elm$html$Html$text(''),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('form-group')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$label,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('form-label')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														isReg ? 'Password (at least 8 characters)' : 'Password')
													])),
												A2(
												$elm$html$Html$input,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('form-input'),
														$elm$html$Html$Attributes$type_('password'),
														$elm$html$Html$Attributes$placeholder('••••••••'),
														$elm$html$Html$Attributes$value(model.ac),
														$elm$html$Html$Events$onInput($author$project$Types$AuthPasswordChanged),
														$elm$html$Html$Attributes$required(true)
													]),
												_List_Nil)
											])),
										A2(
										$elm$html$Html$button,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('btn-primary-full auth-submit'),
												$elm$html$Html$Attributes$type_('submit'),
												$elm$html$Html$Attributes$disabled(model.ar)
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(
												model.ar ? 'Working…' : (isReg ? 'Create Account & Continue' : 'Sign In'))
											]))
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('auth-info-card')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h2,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('auth-info-title')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('How publishing works')
									])),
								A2(
								$elm$html$Html$ol,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('auth-steps')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$li,
										_List_Nil,
										_List_fromArray(
											[
												A2(
												$elm$html$Html$strong,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Create an account')
													])),
												A2(
												$elm$html$Html$p,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Your account owns every seed name you publish — nobody else can overwrite your packages.')
													]))
											])),
										A2(
										$elm$html$Html$li,
										_List_Nil,
										_List_fromArray(
											[
												A2(
												$elm$html$Html$strong,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Generate a scoped API token')
													])),
												A2(
												$elm$html$Html$p,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Create a revocable '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('mrc_...')
															])),
														$elm$html$Html$text(' token per machine or CI pipeline. Only its SHA-256 hash is stored in SQLite.')
													]))
											])),
										A2(
										$elm$html$Html$li,
										_List_Nil,
										_List_fromArray(
											[
												A2(
												$elm$html$Html$strong,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Authenticate the CLI & publish')
													])),
												A2(
												$elm$html$Html$pre,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('auth-code')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('maraca login --token mrc_...\nmaraca shake\nmaraca publish')
													]))
											]))
									]))
							]))
					]))
			]));
};
var $author$project$Views$accountView = function (model) {
	var _v0 = model.av;
	if (_v0.$ === 1) {
		return $author$project$Views$authPageView(model);
	} else {
		var user = _v0.a;
		return A2($author$project$Views$accountDashboardView, model, user);
	}
};
var $author$project$Views$advisoryVersionRange = function (a) {
	var _v0 = a.d2;
	if (!_v0.$) {
		var p = _v0.a;
		return $elm$core$String$isEmpty(
			$elm$core$String$trim(p)) ? a.cd : (a.cd + (' → ' + p));
	} else {
		return $elm$core$String$isEmpty(a.cd) ? 'all versions' : a.cd;
	}
};
var $author$project$Views$referenceLink = function (ref) {
	return A2($elm$core$String$startsWith, 'http', ref) ? A2(
		$elm$html$Html$a,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('adv-ref-link'),
				$elm$html$Html$Attributes$href(ref),
				$elm$html$Html$Attributes$target('_blank')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(
				A3($elm$core$String$slice, 0, 48, ref))
			])) : A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('adv-ref-id')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(ref)
			]));
};
var $author$project$Views$severityMeta = function (sev) {
	switch (sev) {
		case 0:
			return _Utils_Tuple2('sev-critical', 'Critical');
		case 1:
			return _Utils_Tuple2('sev-high', 'High');
		case 2:
			return _Utils_Tuple2('sev-medium', 'Medium');
		case 3:
			return _Utils_Tuple2('sev-low', 'Low');
		default:
			return _Utils_Tuple2('sev-unknown', 'Unknown');
	}
};
var $author$project$Views$severityPill = function (sev) {
	var _v0 = $author$project$Views$severityMeta(sev);
	var cls = _v0.a;
	var label = _v0.b;
	return A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('sev-pill ' + cls)
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(label)
			]));
};
var $elm$core$List$takeReverse = F3(
	function (n, list, kept) {
		takeReverse:
		while (true) {
			if (n <= 0) {
				return kept;
			} else {
				if (!list.b) {
					return kept;
				} else {
					var x = list.a;
					var xs = list.b;
					var $temp$n = n - 1,
						$temp$list = xs,
						$temp$kept = A2($elm$core$List$cons, x, kept);
					n = $temp$n;
					list = $temp$list;
					kept = $temp$kept;
					continue takeReverse;
				}
			}
		}
	});
var $elm$core$List$takeTailRec = F2(
	function (n, list) {
		return $elm$core$List$reverse(
			A3($elm$core$List$takeReverse, n, list, _List_Nil));
	});
var $elm$core$List$takeFast = F3(
	function (ctr, n, list) {
		if (n <= 0) {
			return _List_Nil;
		} else {
			var _v0 = _Utils_Tuple2(n, list);
			_v0$1:
			while (true) {
				_v0$5:
				while (true) {
					if (!_v0.b.b) {
						return list;
					} else {
						if (_v0.b.b.b) {
							switch (_v0.a) {
								case 1:
									break _v0$1;
								case 2:
									var _v2 = _v0.b;
									var x = _v2.a;
									var _v3 = _v2.b;
									var y = _v3.a;
									return _List_fromArray(
										[x, y]);
								case 3:
									if (_v0.b.b.b.b) {
										var _v4 = _v0.b;
										var x = _v4.a;
										var _v5 = _v4.b;
										var y = _v5.a;
										var _v6 = _v5.b;
										var z = _v6.a;
										return _List_fromArray(
											[x, y, z]);
									} else {
										break _v0$5;
									}
								default:
									if (_v0.b.b.b.b && _v0.b.b.b.b.b) {
										var _v7 = _v0.b;
										var x = _v7.a;
										var _v8 = _v7.b;
										var y = _v8.a;
										var _v9 = _v8.b;
										var z = _v9.a;
										var _v10 = _v9.b;
										var w = _v10.a;
										var tl = _v10.b;
										return (ctr > 1000) ? A2(
											$elm$core$List$cons,
											x,
											A2(
												$elm$core$List$cons,
												y,
												A2(
													$elm$core$List$cons,
													z,
													A2(
														$elm$core$List$cons,
														w,
														A2($elm$core$List$takeTailRec, n - 4, tl))))) : A2(
											$elm$core$List$cons,
											x,
											A2(
												$elm$core$List$cons,
												y,
												A2(
													$elm$core$List$cons,
													z,
													A2(
														$elm$core$List$cons,
														w,
														A3($elm$core$List$takeFast, ctr + 1, n - 4, tl)))));
									} else {
										break _v0$5;
									}
							}
						} else {
							if (_v0.a === 1) {
								break _v0$1;
							} else {
								break _v0$5;
							}
						}
					}
				}
				return list;
			}
			var _v1 = _v0.b;
			var x = _v1.a;
			return _List_fromArray(
				[x]);
		}
	});
var $elm$core$List$take = F2(
	function (n, list) {
		return A3($elm$core$List$takeFast, 0, n, list);
	});
var $author$project$Views$advisoryCard = function (adv) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('panel advisory-card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('advisory-card-head')
					]),
				_List_fromArray(
					[
						$author$project$Views$severityPill(adv.eG),
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisory-seed-link')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('pkg-name'),
										$elm$html$Html$Attributes$href(
										$author$project$Views$routeToHash(
											$author$project$Types$SeedDetail(adv.aP))),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo(
											$author$project$Types$SeedDetail(adv.aP)))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(adv.aP)
									]))
							])),
						function () {
						var _v0 = adv.cU;
						if (!_v0.$) {
							var cve = _v0.a;
							return $elm$core$String$isEmpty(
								$elm$core$String$trim(cve)) ? $elm$html$Html$text('') : A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('advisory-cve')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(cve)
									]));
						} else {
							return $elm$html$Html$text('');
						}
					}(),
						function () {
						var _v1 = adv.ep;
						if (!_v1.b) {
							return $elm$html$Html$text('');
						} else {
							var refs = _v1;
							return A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('advisory-refs')
									]),
								A2(
									$elm$core$List$map,
									$author$project$Views$referenceLink,
									A2($elm$core$List$take, 3, refs)));
						}
					}()
					])),
				$elm$core$String$isEmpty(
				$elm$core$String$trim(adv.bQ)) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('advisory-summary')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(adv.bQ)
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('advisory-versions')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisory-versions-label')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Affected')
							])),
						A2(
						$elm$html$Html$code,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisory-versions-code')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								$author$project$Views$advisoryVersionRange(adv))
							]))
					])),
				($elm$core$String$isEmpty(
				$elm$core$String$trim(adv.cY)) || _Utils_eq(adv.cY, adv.bQ)) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('advisory-details')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(adv.cY)
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('advisory-meta')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$span,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text('Published '),
								$elm$html$Html$text(
								$elm$core$String$isEmpty(adv.aM) ? 'recently' : $author$project$Views$shortTimestamp(adv.aM))
							])),
						$elm$core$String$isEmpty(adv.ec) ? $elm$html$Html$text('') : A2(
						$elm$html$Html$span,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(' by ' + adv.ec)
							]))
					]))
			]));
};
var $author$project$Views$advisoriesView = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container advisories-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('advisories-header')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h1,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisories-title')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Security Advisories')
							])),
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisories-osv-badge')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('OSV 1.6.0-compatible')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisories-lead')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Formally verified dependencies can still carry upstream bugs. maraca.dev publishes security advisories in the open '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('OSV 1.6.0')
									])),
								$elm$html$Html$text(' format so humans and CI agents can act on them.')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisories-api-note')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('side-note')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Check your dependency graph from the CLI with '),
										A2(
										$elm$html$Html$code,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text('maraca audit --online')
											])),
										$elm$html$Html$text(', or query the public JSON API directly:')
									])),
								A2($author$project$Views$copySnippet, model.a2, 'curl -s https://maraca.dev/api/v1/advisories'),
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('advisories-api-sub')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Per-seed feed: '),
										A2(
										$elm$html$Html$code,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text('GET /api/v1/seeds/:name/advisories')
											]))
									]))
							]))
					])),
				function () {
				var _v0 = model.aB;
				switch (_v0.$) {
					case 3:
						var advs = _v0.a;
						var active = A2(
							$elm$core$List$filter,
							function (a) {
								return !a.eS;
							},
							advs);
						return $elm$core$List$isEmpty(active) ? A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('panel advisory-empty-card')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('advisory-empty-check')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('✓')
										])),
									A2(
									$elm$html$Html$h2,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('advisory-empty-title')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('0 active security advisories across 3,500+ verified seeds')
										])),
									A2(
									$elm$html$Html$p,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('advisory-empty-sub')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Every published seed and its transitive closure is currently clear of known advisories. New advisories appear here the moment they are published — and '),
											A2(
											$elm$html$Html$code,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text('maraca audit --online')
												])),
											$elm$html$Html$text(' fails your build when one affects your lockfile.')
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('advisory-empty-cmds')
										]),
									_List_fromArray(
										[
											A2($author$project$Views$copySnippet, model.a2, 'maraca audit --online'),
											A2($author$project$Views$copySnippet, model.a2, 'curl -s https://maraca.dev/api/v1/advisories')
										]))
								])) : A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('advisory-list')
								]),
							A2($elm$core$List$map, $author$project$Views$advisoryCard, active));
					case 1:
						return A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('state-box')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('Loading security advisories…')
								]));
					case 0:
						return A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('state-box')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('Loading security advisories…')
								]));
					default:
						return A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('state-box state-err')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('Could not load security advisories. Try again, or query the API at '),
									A2(
									$elm$html$Html$code,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text('/api/v1/advisories')
										])),
									$elm$html$Html$text('.')
								]));
				}
			}()
			]));
};
var $author$project$Types$BenchQueryChanged = function (a) {
	return {$: 9, a: a};
};
var $author$project$Types$ToggleBenchH2hOnly = {$: 10};
var $elm$html$Html$Attributes$checked = $elm$html$Html$Attributes$boolProperty('checked');
var $elm$html$Html$h3 = _VirtualDom_node('h3');
var $author$project$Views$heroStat = F3(
	function (num, label, sub) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('hero-stat')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('hero-stat-num')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(num)
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('hero-stat-meta')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('hero-stat-label')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(label)
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('hero-stat-sub')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(sub)
								]))
						]))
				]));
	});
var $elm$core$Basics$modBy = _Basics_modBy;
var $elm$core$Basics$round = _Basics_round;
var $author$project$Views$format2 = function (x) {
	var scaled = $elm$core$Basics$round(x * 100.0);
	var whole = (scaled / 100) | 0;
	var frac = A2($elm$core$Basics$modBy, 100, scaled);
	var fracStr = (frac < 10) ? ('0' + $elm$core$String$fromInt(frac)) : $elm$core$String$fromInt(frac);
	return $elm$core$String$fromInt(whole) + ('.' + fracStr);
};
var $author$project$Views$formatLatency = function (ns) {
	return (ns >= 1000000.0) ? ($author$project$Views$format2(ns / 1000000.0) + ' ms') : ((ns >= 1000.0) ? ($author$project$Views$format2(ns / 1000.0) + ' µs') : ($author$project$Views$format2(ns) + ' ns'));
};
var $author$project$Views$formatThroughput = function (mb) {
	return (mb >= 1000.0) ? ($author$project$Views$format2(mb / 1000.0) + ' GB/s') : ($author$project$Views$format2(mb) + ' MB/s');
};
var $elm$html$Html$td = _VirtualDom_node('td');
var $author$project$Views$tierInlineMeta = F3(
	function (proved, tier, label) {
		if ((!proved) || (tier === 'unproved_bin')) {
			return _Utils_Tuple3('proof-inline proof-tier-unproved', '⚠ Unproved', 'Compiled without AnTT proofs (proved = false).');
		} else {
			switch (tier) {
				case 'full_spec':
					return _Utils_Tuple3('proof-inline proof-tier-functional', '★ Full Spec', 'Highest tier: 100% of public functions carry value-level AnTT specs with 0 axioms and 0 proof holes.');
				case 'proof_root':
					return _Utils_Tuple3('proof-inline proof-tier-root', '⊢ Proof Root', 'Pure AnTT mathematical definitions & theorems checked with 0 proof holes.');
				case 'verified_bin':
					return _Utils_Tuple3('proof-inline proof-tier-functional', '✓ Verified Binary', 'Executable formally proved by Rattle + AnTT with 0 axioms and 0 proof holes.');
				case 'partial_spec':
					return _Utils_Tuple3(
						'proof-inline proof-tier-partial',
						'◐ Partial Spec',
						$elm$core$String$isEmpty(label) ? 'Bounds/shape contracts or proof mutant survived — not full value-level spec equivalence yet.' : label);
				case 'partial_functional':
					return _Utils_Tuple3('proof-inline proof-tier-partial-func', '◐ Partial Functional', 'Some public functions carry functional ensures contracts; others prove memory safety only.');
				case 'total_safe':
					return _Utils_Tuple3('proof-inline proof-tier-total', '✓ Total & Safe', 'Termination, memory safety, and overflow freedom proved; no functional ensures contracts yet.');
				default:
					return _Utils_Tuple3('proof-inline proof-tier-io', '◈ Memory Safe', 'Memory and bounds safety proved by Rattle/AnTT; no functional ensures contracts on public functions yet.');
			}
		}
	});
var $elm$html$Html$tr = _VirtualDom_node('tr');
var $author$project$Views$leaderboardRow = function (item) {
	var _v0 = A3($author$project$Views$tierInlineMeta, item.ay, item.V, item.ag);
	var tierCls = _v0.a;
	var tierLabel = _v0.b;
	var tierTip = _v0.c;
	return A2(
		$elm$html$Html$tr,
		_List_Nil,
		_List_fromArray(
			[
				A2(
				$elm$html$Html$td,
				_List_Nil,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								A2($elm$html$Html$Attributes$style, 'display', 'flex'),
								A2($elm$html$Html$Attributes$style, 'flex-wrap', 'wrap'),
								A2($elm$html$Html$Attributes$style, 'align-items', 'center'),
								A2($elm$html$Html$Attributes$style, 'gap', '0.4rem')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('pkg-name'),
										$elm$html$Html$Attributes$href(
										$author$project$Views$routeToHash(
											$author$project$Types$SeedDetail(item.aP))),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo(
											$author$project$Types$SeedDetail(item.aP)))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(item.aP)
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('pkg-ver')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('v' + item.bJ)
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class(tierCls),
										$elm$html$Html$Attributes$title(tierTip)
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(tierLabel)
									]))
							])),
						(item.cn > 1) ? A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('muted-cell'),
								A2($elm$html$Html$Attributes$style, 'font-size', '0.78rem'),
								A2($elm$html$Html$Attributes$style, 'margin-top', '0.2rem')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								$elm$core$String$fromInt(item.cn) + ' pub fns benchmarked')
							])) : $elm$html$Html$text('')
					])),
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mono')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(item.bb)
							])),
						$elm$core$String$isEmpty(item.bn) ? $elm$html$Html$text('') : A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('muted-cell'),
								A2($elm$html$Html$Attributes$style, 'font-size', '0.78rem')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(item.bn)
							]))
					])),
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mono'),
						A2($elm$html$Html$Attributes$style, 'white-space', 'nowrap')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(
								$author$project$Views$formatLatency(item.bt))
							])),
						function () {
						var _v1 = item.bU;
						if (!_v1.$) {
							var mb = _v1.a;
							return A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-cell'),
										A2($elm$html$Html$Attributes$style, 'font-size', '0.78rem')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										$author$project$Views$formatThroughput(mb))
									]));
						} else {
							return $elm$html$Html$text('');
						}
					}()
					])),
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mono'),
						A2($elm$html$Html$Attributes$style, 'white-space', 'nowrap')
					]),
				_List_fromArray(
					[
						function () {
						var _v2 = item.aY;
						if (!_v2.$) {
							var bns = _v2.a;
							return $elm$html$Html$text(
								$author$project$Views$formatLatency(bns));
						} else {
							return A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-cell')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('—')
									]));
						}
					}()
					])),
				A2(
				$elm$html$Html$td,
				_List_Nil,
				_List_fromArray(
					[
						function () {
						var _v3 = item.bN;
						if (!_v3.$) {
							var sx = _v3.a;
							return A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class(
										(sx >= 1.0) ? 'proof-inline proof-ok' : 'proof-inline proof-warn')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										'⚡ ' + ($author$project$Views$format2(sx) + ('×' + ($elm$core$String$isEmpty(item.aX) ? '' : (' vs ' + item.aX)))))
									]));
						} else {
							return A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-cell')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										$elm$core$String$isEmpty(item.aX) ? 'Rattle latency only' : item.aX)
									]));
						}
					}()
					])),
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('muted-cell'),
						A2($elm$html$Html$Attributes$style, 'font-size', '0.82rem')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						_Utils_ap(
							item.bg,
							$elm$core$String$isEmpty(item.bf) ? '' : (' · ' + item.bf)))
					]))
			]));
};
var $elm$html$Html$table = _VirtualDom_node('table');
var $elm$html$Html$tbody = _VirtualDom_node('tbody');
var $elm$html$Html$th = _VirtualDom_node('th');
var $elm$html$Html$thead = _VirtualDom_node('thead');
var $author$project$Views$benchmarksLeaderboardView = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container dir-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('dir-header')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h1,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-title')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('⚡ Speed Benchmarks — Formally Verified Rattle vs Rust & C')
									])),
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-sub')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Every benchmark is hardware-tagged (CPU, arch, compiler SHA-256) and compared head-to-head against native -O3 Rust/C baselines with anti-DCE black_box wrapping. Proved bounds-check elimination + zero runtime panics let Rattle match or beat unverified native code.')
									]))
							]))
					])),
				function () {
				var _v0 = model.bp;
				if (_v0.$ === 1) {
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('state-box')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Loading hardware-tagged benchmark leaderboard…')
							]));
				} else {
					var lb = _v0.a;
					var q = $elm$core$String$toLower(
						$elm$core$String$trim(model.aZ));
					var filtered = A2(
						$elm$core$List$filter,
						function (item) {
							return ((!model.aE) || (!_Utils_eq(item.bN, $elm$core$Maybe$Nothing))) && ($elm$core$String$isEmpty(q) || (A2(
								$elm$core$String$contains,
								q,
								$elm$core$String$toLower(item.aP)) || (A2(
								$elm$core$String$contains,
								q,
								$elm$core$String$toLower(item.bb)) || (A2(
								$elm$core$String$contains,
								q,
								$elm$core$String$toLower(item.aX)) || A2(
								$elm$core$String$contains,
								q,
								$elm$core$String$toLower(item.aw))))));
						},
						lb.aG);
					return A2(
						$elm$html$Html$div,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('hero-stats'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem'),
										A2($elm$html$Html$Attributes$style, 'grid-template-columns', 'repeat(4, minmax(0, 1fr))')
									]),
								_List_fromArray(
									[
										A3(
										$author$project$Views$heroStat,
										$elm$core$String$fromInt(lb.co),
										'Benchmarked Seeds',
										'hardware-tagged runs'),
										A3(
										$author$project$Views$heroStat,
										$elm$core$String$fromInt(lb.dz),
										'Head-to-Head vs Rust/C',
										'identical workload comparisons'),
										A3(
										$author$project$Views$heroStat,
										$elm$core$String$fromInt(lb.dj),
										'Faster / On-Par (≥1.0×)',
										'beating or matching -O3 native'),
										A3(
										$author$project$Views$heroStat,
										$elm$core$String$fromInt(lb.ff),
										'Total Runs Logged',
										'across CPUs & versions')
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel'),
										A2($elm$html$Html$Attributes$style, 'padding', '1rem 1.25rem'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'display', 'flex'),
												A2($elm$html$Html$Attributes$style, 'flex-wrap', 'wrap'),
												A2($elm$html$Html$Attributes$style, 'gap', '1rem'),
												A2($elm$html$Html$Attributes$style, 'align-items', 'center'),
												A2($elm$html$Html$Attributes$style, 'justify-content', 'space-between')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$input,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('topbar-search-input'),
														A2($elm$html$Html$Attributes$style, 'max-width', '360px'),
														A2($elm$html$Html$Attributes$style, 'background', '#fff'),
														A2($elm$html$Html$Attributes$style, 'color', '#111827'),
														A2($elm$html$Html$Attributes$style, 'border', '1px solid #d1d5db'),
														$elm$html$Html$Attributes$type_('search'),
														$elm$html$Html$Attributes$placeholder('Filter by seed, function, or baseline (e.g. lz4, sha256, serde_json)…'),
														$elm$html$Html$Attributes$value(model.aZ),
														$elm$html$Html$Events$onInput($author$project$Types$BenchQueryChanged)
													]),
												_List_Nil),
												A2(
												$elm$html$Html$label,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('check-row'),
														A2($elm$html$Html$Attributes$style, 'margin', '0')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$input,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$type_('checkbox'),
																$elm$html$Html$Attributes$checked(model.aE),
																$elm$html$Html$Events$onClick($author$project$Types$ToggleBenchH2hOnly)
															]),
														_List_Nil),
														A2(
														$elm$html$Html$span,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Head-to-head vs Rust/C only')
															]))
													])),
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('muted-cell')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														'Showing ' + ($elm$core$String$fromInt(
															$elm$core$List$length(filtered)) + (' of ' + ($elm$core$String$fromInt(lb.co) + ' benchmarked seeds'))))
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('table-wrap')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$table,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('data-table')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$thead,
														_List_Nil,
														_List_fromArray(
															[
																A2(
																$elm$html$Html$tr,
																_List_Nil,
																_List_fromArray(
																	[
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Seed & Proof Tier')
																			])),
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Peak Function')
																			])),
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Rattle')
																			])),
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Baseline')
																			])),
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Speedup vs External')
																			])),
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Hardware')
																			]))
																	]))
															])),
														A2(
														$elm$html$Html$tbody,
														_List_Nil,
														A2($elm$core$List$map, $author$project$Views$leaderboardRow, filtered))
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel'),
										A2($elm$html$Html$Attributes$style, 'padding', '1rem 1.25rem'),
										A2($elm$html$Html$Attributes$style, 'margin-top', '1.25rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h3,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('filter-title'),
												A2($elm$html$Html$Attributes$style, 'margin-bottom', '0.5rem')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Submit your own hardware-tagged head-to-head benchmarks')
											])),
										A2($author$project$Views$copySnippet, model.a2, 'maraca bench --from-json bench-results.json --publish')
									]))
							]));
				}
			}()
			]));
};
var $author$project$Types$BuilderApplyPreset = function (a) {
	return {$: 54, a: a};
};
var $author$project$Types$BuilderClearSelection = {$: 56};
var $author$project$Types$BuilderCopyShareUrl = {$: 57};
var $author$project$Types$BuilderQueryChanged = function (a) {
	return {$: 52, a: a};
};
var $author$project$Types$BuilderTogglePkg = function (a) {
	return {$: 53, a: a};
};
var $author$project$Views$proofInlineSummary = function (s) {
	var closureSuffix = (s.b$ && (s.cD > 1)) ? (' · ' + ($elm$core$String$fromInt(s.cD) + ' pkgs')) : '';
	var axSuffix = (s.bW > 0) ? (' · ' + ($elm$core$String$fromInt(s.bW) + ' axioms')) : '';
	var _v0 = A3($author$project$Views$tierInlineMeta, s.ay, s.V, s.ag);
	var cls = _v0.a;
	var shortLabel = _v0.b;
	var tip = _v0.c;
	var finalCls = (s.bW > 0) ? 'proof-inline proof-axioms' : cls;
	return A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class(finalCls),
				$elm$html$Html$Attributes$title(
				_Utils_ap(
					tip,
					(s.b$ && (s.cD > 1)) ? (' Closure verified together (' + ($elm$core$String$fromInt(s.cD) + ' packages, same compiler SHA-256).')) : ''))
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(
				_Utils_ap(
					shortLabel,
					_Utils_ap(closureSuffix, axSuffix)))
			]));
};
var $author$project$Views$formatScoreTenths = function (tenths) {
	var whole = (tenths / 10) | 0;
	var frac = A2($elm$core$Basics$modBy, 10, tenths);
	return (!frac) ? $elm$core$String$fromInt(whole) : ($elm$core$String$fromInt(whole) + ('.' + $elm$core$String$fromInt(frac)));
};
var $author$project$Views$scoreGradeClass = function (grade) {
	return A2($elm$core$String$startsWith, 'A', grade) ? 'score-pill-a' : (A2($elm$core$String$startsWith, 'B', grade) ? 'score-pill-b' : (A2($elm$core$String$startsWith, 'C', grade) ? 'score-pill-c' : 'score-pill-d'));
};
var $author$project$Views$scorePillSummary = F3(
	function (score, scoreTenths, grade) {
		return ((score <= 0) || $elm$core$String$isEmpty(grade)) ? $elm$html$Html$text('') : A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					'score-pill ' + $author$project$Views$scoreGradeClass(grade)),
					$elm$html$Html$Attributes$title(
					'Verification-first quality score: ' + ($author$project$Views$formatScoreTenths(scoreTenths) + ('/100 (Grade ' + (grade + ')'))))
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(
					grade + (' · ' + $author$project$Views$formatScoreTenths(scoreTenths)))
				]));
	});
var $author$project$Views$builderPickRow = F2(
	function (selected, s) {
		var isSelected = A2($elm$core$List$member, s.bs, selected);
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					'builder-pkg-row' + (isSelected ? ' builder-pkg-row-selected' : ''))
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('builder-pkg-main')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$a,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('pkg-name-lg'),
									$elm$html$Html$Attributes$href('/#/seeds/' + s.bs),
									$elm$html$Html$Events$onClick(
									$author$project$Types$NavigateTo(
										$author$project$Types$SeedDetail(s.bs)))
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(s.bs)
								])),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('pkg-ver')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('v' + s.bo)
								])),
							$author$project$Views$proofInlineSummary(s),
							A3($author$project$Views$scorePillSummary, s.W, s.X, s.aI),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('meta-item'),
									A2($elm$html$Html$Attributes$style, 'margin-left', '0.5rem')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(s.bq)
								]))
						])),
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('builder-pkg-desc')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(s.aw)
						])),
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class(
							'builder-add-btn' + (isSelected ? ' builder-add-btn-on' : '')),
							$elm$html$Html$Attributes$type_('button'),
							$elm$html$Html$Events$onClick(
							$author$project$Types$BuilderTogglePkg(s.bs)),
							$elm$html$Html$Attributes$title(
							isSelected ? 'Remove from stack' : 'Add to stack')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							isSelected ? '✓ Added' : '+ Add')
						]))
				]));
	});
var $author$project$Views$uniqueKeepOrderLocal = function (xs) {
	var step = F2(
		function (x, _v0) {
			var seen = _v0.a;
			var acc = _v0.b;
			return A2($elm$core$List$member, x, seen) ? _Utils_Tuple2(seen, acc) : _Utils_Tuple2(
				A2($elm$core$List$cons, x, seen),
				A2($elm$core$List$cons, x, acc));
		});
	return $elm$core$List$reverse(
		A3(
			$elm$core$List$foldl,
			step,
			_Utils_Tuple2(_List_Nil, _List_Nil),
			xs).b);
};
var $author$project$Views$builderSnippetFor = F3(
	function (tab, selected, selectedSeeds) {
		var verOf = function (name) {
			return A2(
				$elm$core$Maybe$withDefault,
				'0.1.0',
				A2(
					$elm$core$Maybe$map,
					function (s) {
						return s.bo;
					},
					$elm$core$List$head(
						A2(
							$elm$core$List$filter,
							function (s) {
								return _Utils_eq(s.bs, name);
							},
							selectedSeeds))));
		};
		var licenses = $author$project$Views$uniqueKeepOrderLocal(
			A2(
				$elm$core$List$map,
				function (s) {
					return $elm$core$String$trim(s.bq);
				},
				A2(
					$elm$core$List$filter,
					function (s) {
						return !$elm$core$String$isEmpty(
							$elm$core$String$trim(s.bq));
					},
					selectedSeeds)));
		var licenseLine = $elm$core$List$isEmpty(licenses) ? '' : ('\nallowed_licenses = [' + (A2(
			$elm$core$String$join,
			', ',
			A2(
				$elm$core$List$map,
				function (l) {
					return '\"' + (l + '\"');
				},
				licenses)) + ']'));
		switch (tab) {
			case 'toml':
				return '[dependencies]\n' + (A2(
					$elm$core$String$join,
					'\n',
					A2(
						$elm$core$List$map,
						function (name) {
							return name + (' = \"^' + (verOf(name) + '\"'));
						},
						selected)) + ('\n\n[policy]\nlevel = \"used_functional\"' + (licenseLine + '\n')));
			case 'cargo':
				return A2(
					$elm$core$String$join,
					'\n',
					A2(
						$elm$core$List$map,
						function (name) {
							return 'cargo-rattle add ' + (name + ' --index maraca');
						},
						selected)) + '\n';
			case 'bazel':
				return '# .bazelrc: common --registry=https://maraca.dev/bcr\n' + (A2(
					$elm$core$String$join,
					'\n',
					A2(
						$elm$core$List$map,
						function (name) {
							return 'bazel_dep(name = \"' + (name + ('\", version = \"' + (verOf(name) + '\")')));
						},
						selected)) + '\n');
			default:
				return 'maraca new my_app && cd my_app\n' + ('maraca add ' + (A2($elm$core$String$join, ' ', selected) + '\nmaraca shake\n'));
		}
	});
var $author$project$Types$BuilderSelectTab = function (a) {
	return {$: 55, a: a};
};
var $author$project$Views$builderTabBtn = F3(
	function (activeTab, id, label) {
		return A2(
			$elm$html$Html$button,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					'tab-btn' + (_Utils_eq(activeTab, id) ? ' tab-btn-active' : '')),
					$elm$html$Html$Attributes$type_('button'),
					$elm$html$Html$Events$onClick(
					$author$project$Types$BuilderSelectTab(id))
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(label)
				]));
	});
var $elm$core$Basics$min = F2(
	function (x, y) {
		return (_Utils_cmp(x, y) < 0) ? x : y;
	});
var $elm$core$List$minimum = function (list) {
	if (list.b) {
		var x = list.a;
		var xs = list.b;
		return $elm$core$Maybe$Just(
			A3($elm$core$List$foldl, $elm$core$Basics$min, x, xs));
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $elm$core$Basics$negate = function (n) {
	return -n;
};
var $elm$core$List$sortBy = _List_sortBy;
var $author$project$Views$stackPresets = _List_fromArray(
	[
		_Utils_Tuple2(
		'TLS & Crypto',
		_List_fromArray(
			['sha256', 'rattle_tls_crypto', 'rattle_tls_aes'])),
		_Utils_Tuple2(
		'Async & Postgres',
		_List_fromArray(
			['rattle_async', 'rattle_pg_core', 'rattle_migrate'])),
		_Utils_Tuple2(
		'JSON & Formats',
		_List_fromArray(
			['rattlery_json', 'ini', 'url_parts'])),
		_Utils_Tuple2(
		'Verified CLI Tools',
		_List_fromArray(
			['merm', 'markitdown_rattle', 'vhs_rattle']))
	]);
var $author$project$Views$builderView = function (model) {
	var totalCount = $elm$core$List$length(model.s);
	var qLower = $elm$core$String$toLower(
		$elm$core$String$trim(model.ad));
	var pool = $elm$core$String$isEmpty(qLower) ? model.ap : _Utils_ap(model.ap, model.ct);
	var selectedSeeds = A2(
		$elm$core$List$filterMap,
		function (name) {
			return $elm$core$List$head(
				A2(
					$elm$core$List$filter,
					function (s) {
						return _Utils_eq(s.bs, name);
					},
					pool));
		},
		model.s);
	var provedCount = $elm$core$List$length(
		A2(
			$elm$core$List$filter,
			function ($) {
				return $.ay;
			},
			selectedSeeds));
	var snippet = A3($author$project$Views$builderSnippetFor, model.a1, model.s, selectedSeeds);
	var missingNames = A2(
		$elm$core$List$filter,
		function (n) {
			return !A2(
				$elm$core$List$member,
				n,
				A2(
					$elm$core$List$map,
					function ($) {
						return $.bs;
					},
					pool));
		},
		model.s);
	var matches = function (s) {
		return $elm$core$String$isEmpty(qLower) || (A2(
			$elm$core$String$contains,
			qLower,
			$elm$core$String$toLower(s.bs)) || (A2(
			$elm$core$String$contains,
			qLower,
			$elm$core$String$toLower(s.aw)) || A2(
			$elm$core$List$any,
			function (k) {
				return A2(
					$elm$core$String$contains,
					qLower,
					$elm$core$String$toLower(k));
			},
			s.bm)));
	};
	var results = A2(
		$elm$core$List$sortBy,
		function (s) {
			return -s.X;
		},
		A2($elm$core$List$filter, matches, pool));
	var lowestScoreLabel = function () {
		var _v1 = A2(
			$elm$core$List$filter,
			function (s) {
				return s.X > 0;
			},
			selectedSeeds);
		if (!_v1.b) {
			return 'n/a';
		} else {
			var seeds = _v1;
			return $author$project$Views$formatScoreTenths(
				A2(
					$elm$core$Maybe$withDefault,
					0,
					$elm$core$List$minimum(
						A2(
							$elm$core$List$map,
							function ($) {
								return $.X;
							},
							seeds))));
		}
	}();
	var licenseCount = $elm$core$List$length(
		$author$project$Views$uniqueKeepOrderLocal(
			A2(
				$elm$core$List$map,
				function (s) {
					return $elm$core$String$trim(s.bq);
				},
				A2(
					$elm$core$List$filter,
					function (s) {
						return !$elm$core$String$isEmpty(
							$elm$core$String$trim(s.bq));
					},
					selectedSeeds))));
	var emptyState = $elm$core$List$isEmpty(pool) && $elm$core$String$isEmpty(qLower);
	var anyFetching = emptyState || (!model.at);
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container builder-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('builder-header')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h1,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('builder-title')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Stack Builder')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('builder-sub')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Pick verified packages, inspect their combined proof tiers, licenses, and scores, then copy ready-to-paste snippets for maraca CLI, maraca.toml, cargo-rattle, or Bazel bzlmod. Share your stack with a deep link.')
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('builder-layout')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('builder-col-left')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('builder-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$input,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-search-input'),
												$elm$html$Html$Attributes$type_('search'),
												$elm$html$Html$Attributes$placeholder('Search verified seeds (e.g. tls, json, async)…'),
												$elm$html$Html$Attributes$value(model.ad),
												$elm$html$Html$Events$onInput($author$project$Types$BuilderQueryChanged)
											]),
										_List_Nil)
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('builder-presets')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$span,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-presets-label')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Starter stacks:')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-presets-row')
											]),
										A2(
											$elm$core$List$map,
											function (_v0) {
												var label = _v0.a;
												var pkgs = _v0.b;
												return A2(
													$elm$html$Html$button,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('builder-preset-btn'),
															$elm$html$Html$Attributes$type_('button'),
															$elm$html$Html$Events$onClick(
															$author$project$Types$BuilderApplyPreset(pkgs)),
															$elm$html$Html$Attributes$title(
															'Add ' + (A2($elm$core$String$join, ', ', pkgs) + ' to your stack'))
														]),
													_List_fromArray(
														[
															$elm$html$Html$text(label)
														]));
											},
											$author$project$Views$stackPresets))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('builder-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-panel-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$h2,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-panel-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Verified packages')
													])),
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-panel-count')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														$elm$core$String$isEmpty(qLower) ? ($elm$core$String$fromInt(
															$elm$core$List$length(results)) + ' packages') : ($elm$core$String$fromInt(
															$elm$core$List$length(results)) + ' matches'))
													]))
											])),
										$elm$core$List$isEmpty(results) ? A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('state-box')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(
												anyFetching ? 'Loading verified seeds…' : ('No verified seeds match “' + ($elm$core$String$trim(model.ad) + '”.')))
											])) : A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-pkg-list')
											]),
										A2(
											$elm$core$List$map,
											$author$project$Views$builderPickRow(model.s),
											A2($elm$core$List$take, 200, results)))
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('builder-col-right')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('builder-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-panel-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$h2,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-panel-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														'Selected stack (' + ($elm$core$String$fromInt(totalCount) + ')'))
													])),
												(totalCount > 0) ? A2(
												$elm$html$Html$button,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-clear-btn'),
														$elm$html$Html$Attributes$type_('button'),
														$elm$html$Html$Events$onClick($author$project$Types$BuilderClearSelection)
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Clear')
													])) : $elm$html$Html$text('')
											])),
										$elm$core$List$isEmpty(model.s) ? A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-empty-note')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Nothing selected yet — search on the left, or start from a one-click starter stack above.')
											])) : A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-pills')
											]),
										A2(
											$elm$core$List$map,
											function (name) {
												return A2(
													$elm$html$Html$span,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('builder-sel-pill')
														]),
													_List_fromArray(
														[
															A2(
															$elm$html$Html$a,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('builder-sel-pill-name'),
																	$elm$html$Html$Attributes$href('/#/seeds/' + name),
																	$elm$html$Html$Events$onClick(
																	$author$project$Types$NavigateTo(
																		$author$project$Types$SeedDetail(name)))
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(name)
																])),
															A2(
															$elm$html$Html$button,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('builder-sel-pill-x'),
																	$elm$html$Html$Attributes$type_('button'),
																	$elm$html$Html$Events$onClick(
																	$author$project$Types$BuilderTogglePkg(name)),
																	$elm$html$Html$Attributes$title('Remove ' + (name + ' from stack'))
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('×')
																]))
														]));
											},
											model.s)),
										(!$elm$core$List$isEmpty(missingNames)) ? A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-missing-note')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(
												'Loading metadata for: ' + A2($elm$core$String$join, ', ', missingNames))
											])) : $elm$html$Html$text(''),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-share-row')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$button,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-share-btn'),
														$elm$html$Html$Attributes$type_('button'),
														$elm$html$Html$Events$onClick($author$project$Types$BuilderCopyShareUrl)
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														model.J ? 'Share URL copied ✓' : 'Copy Share URL')
													])),
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-share-url')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														'https://maraca.dev/#' + $author$project$Views$builderShareHash(model.s))
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('builder-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Stack summary')
											])),
										(!totalCount) ? A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-empty-note')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Select packages to see combined proof tiers, licenses, and scores.')
											])) : A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-summary-grid')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-summary-item')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(totalCount))
															])),
														A2(
														$elm$html$Html$span,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(
																(totalCount === 1) ? ' package in stack' : ' packages in stack')
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-summary-item')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(provedCount) + ('/' + $elm$core$String$fromInt(totalCount)))
															])),
														A2(
														$elm$html$Html$span,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('proved (machine-checked)')
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-summary-item')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(licenseCount))
															])),
														A2(
														$elm$html$Html$span,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(
																(licenseCount === 1) ? ' distinct license' : ' distinct licenses')
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-summary-item')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(lowestScoreLabel)
															])),
														A2(
														$elm$html$Html$span,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('lowest score in stack (/100)')
															]))
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('builder-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Install snippets')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-tabs')
											]),
										_List_fromArray(
											[
												A3($author$project$Views$builderTabBtn, model.a1, 'maraca', 'maraca CLI'),
												A3($author$project$Views$builderTabBtn, model.a1, 'toml', 'maraca.toml'),
												A3($author$project$Views$builderTabBtn, model.a1, 'cargo', 'cargo-rattle'),
												A3($author$project$Views$builderTabBtn, model.a1, 'bazel', 'Bazel bzlmod')
											])),
										$elm$core$List$isEmpty(model.s) ? A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('builder-empty-note')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Pick packages on the left and a ready-to-paste install snippet appears here.')
											])) : A2(
										$elm$html$Html$div,
										_List_Nil,
										_List_fromArray(
											[
												A2(
												$elm$html$Html$pre,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-output')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(snippet)
													])),
												A2(
												$elm$html$Html$button,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('builder-copy-btn'),
														$elm$html$Html$Attributes$type_('button'),
														$elm$html$Html$Events$onClick(
														$author$project$Types$CopyInstall(snippet))
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														_Utils_eq(
															model.a2,
															$elm$core$Maybe$Just(snippet)) ? 'Copied ✓' : 'Copy to clipboard')
													]))
											]))
									]))
							]))
					]))
			]));
};
var $author$project$Types$CraterFilterChanged = function (a) {
	return {$: 47, a: a};
};
var $author$project$Types$CraterSearchChanged = function (a) {
	return {$: 48, a: a};
};
var $author$project$Views$statusPillClass = function (status) {
	switch (status) {
		case 'proved':
			return 'kind-pill kind-lib';
		case 'refused':
			return 'kind-pill kind-bin';
		default:
			return 'kind-pill kind-root';
	}
};
var $author$project$Views$craterPackageCard = F2(
	function (copiedCmd, pkg) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel tc-card')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('tc-head')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('tc-title-group')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$a,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('tc-title'),
											$elm$html$Html$Attributes$href('/seeds/' + pkg.bs)
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(pkg.bs)
										])),
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('pkg-ver')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(pkg.b0)
										])),
									function () {
									var _v0 = pkg.d$;
									if (!_v0.$) {
										var owner = _v0.a;
										return A2(
											$elm$html$Html$span,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('kind-pill kind-bin')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('@' + owner)
												]));
									} else {
										return $elm$html$Html$text('');
									}
								}(),
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class(
											$author$project$Views$statusPillClass(pkg.d5))
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(pkg.d5)
										]))
								]))
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('tc-meta')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							'Downloads: ' + $elm$core$String$fromInt(pkg.Q)),
							$elm$html$Html$text(' · '),
							$elm$html$Html$text(
							'Proof Steps: ' + function () {
								var _v1 = pkg.d6;
								if (!_v1.$) {
									var steps = _v1.a;
									return $elm$core$String$fromInt(steps);
								} else {
									return '—';
								}
							}()),
							$elm$html$Html$text(' · '),
							$elm$html$Html$text(
							'Proof Time: ' + function () {
								var _v2 = pkg.d4;
								if (!_v2.$) {
									var ms = _v2.a;
									return $elm$core$String$fromInt(ms) + ' ms';
								} else {
									return '—';
								}
							}())
						])),
					(!$elm$core$String$isEmpty(pkg.d3)) ? A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('tc-note')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(pkg.d3)
						])) : $elm$html$Html$text('')
				]));
	});
var $author$project$Views$filterChip = F3(
	function (label, current, toMsg) {
		return A2(
			$elm$html$Html$button,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					'filter-chip' + (_Utils_eq(current, label) ? ' filter-chip-active' : '')),
					$elm$html$Html$Attributes$type_('button'),
					$elm$html$Html$Events$onClick(
					toMsg(label))
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(label)
				]));
	});
var $author$project$Views$trimFloat = function (f) {
	var tenths = $elm$core$Basics$round(f * 10);
	var whole = (tenths / 10) | 0;
	var frac = A2($elm$core$Basics$modBy, 10, tenths);
	return (!frac) ? $elm$core$String$fromInt(whole) : ($elm$core$String$fromInt(whole) + ('.' + $elm$core$String$fromInt(frac)));
};
var $author$project$Views$craterView = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container dir-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('dir-header')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h1,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-title')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Ecosystem Crater Dashboard')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-sub')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Compiler-neutral multi-toolchain compatibility: Anthropic Rattle 0.1.0 vs Rattle Foundation v0.1.0-preview.4')
							]))
					])),
				function () {
				var _v0 = model.a3;
				if (_v0.$ === 1) {
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('state-box')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Loading crater data…')
							]));
				} else {
					var crater = _v0.a;
					var filteredPkgs = function () {
						var byFilter = function () {
							var _v2 = model.a4;
							switch (_v2) {
								case 'Proved':
									return A2(
										$elm$core$List$filter,
										function (p) {
											return p.d5 === 'proved';
										},
										crater.bw);
								case 'Refused':
									return A2(
										$elm$core$List$filter,
										function (p) {
											return p.d5 === 'refused';
										},
										crater.bw);
								case 'Timeout':
									return A2(
										$elm$core$List$filter,
										function (p) {
											return p.d5 === 'timeout';
										},
										crater.bw);
								default:
									return crater.bw;
							}
						}();
						var bySearch = $elm$core$String$isEmpty(
							$elm$core$String$trim(model.a5)) ? byFilter : A2(
							$elm$core$List$filter,
							function (p) {
								return A2(
									$elm$core$String$contains,
									$elm$core$String$toLower(
										$elm$core$String$trim(model.a5)),
									$elm$core$String$toLower(p.bs));
							},
							byFilter);
						return bySearch;
					}();
					return A2(
						$elm$html$Html$div,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '2rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Pass Rate Summary')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('stat-grid')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Pass Rate')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$author$project$Views$trimFloat(crater.d1) + '%')
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Total Packages')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(crater.e8))
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Proved')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(crater.ay))
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Refused')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(crater.eq))
															]))
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('stat-grid')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Median Proof Time')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(crater.dM) + ' ms')
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('P95 Proof Time')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(crater.d0) + ' ms')
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Total AnTT Steps')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(crater.fh))
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Compile Errors')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(crater.cF))
															]))
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '2rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Failure Buckets')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('bucket-list')
											]),
										A2(
											$elm$core$List$map,
											function (_v1) {
												var bucket = _v1.a;
												var data = _v1.b;
												return A2(
													$elm$html$Html$div,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('failure-bucket')
														]),
													_List_fromArray(
														[
															A2(
															$elm$html$Html$strong,
															_List_Nil,
															_List_fromArray(
																[
																	$elm$html$Html$text(bucket)
																])),
															$elm$html$Html$text(
															': ' + $elm$core$String$fromInt(data.cL)),
															(!$elm$core$List$isEmpty(data.dc)) ? $elm$html$Html$text(
															' (e.g. ' + (A2(
																$elm$core$String$join,
																', ',
																A2($elm$core$List$take, 3, data.dc)) + '…)')) : $elm$html$Html$text('')
														]));
											},
											$elm$core$Dict$toList(crater.di)))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('filter-row')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('filter-chips')
													]),
												_List_fromArray(
													[
														A3($author$project$Views$filterChip, 'All', model.a4, $author$project$Types$CraterFilterChanged),
														A3($author$project$Views$filterChip, 'Proved', model.a4, $author$project$Types$CraterFilterChanged),
														A3($author$project$Views$filterChip, 'Refused', model.a4, $author$project$Types$CraterFilterChanged),
														A3($author$project$Views$filterChip, 'Timeout', model.a4, $author$project$Types$CraterFilterChanged)
													])),
												A2(
												$elm$html$Html$input,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('search-input'),
														$elm$html$Html$Attributes$type_('search'),
														$elm$html$Html$Attributes$placeholder('Search packages…'),
														$elm$html$Html$Attributes$value(model.a5),
														$elm$html$Html$Events$onInput($author$project$Types$CraterSearchChanged)
													]),
												_List_Nil)
											])),
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Package Compatibility')
											])),
										$elm$core$List$isEmpty(filteredPkgs) ? A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('state-box')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('No packages match the current filter.')
											])) : A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('tc-list')
											]),
										A2(
											$elm$core$List$map,
											$author$project$Views$craterPackageCard(model.a2),
											filteredPkgs))
									]))
							]));
				}
			}()
			]));
};
var $author$project$Types$NoOp = {$: 0};
var $author$project$Types$RunVersionDiff = F3(
	function (a, b, c) {
		return {$: 60, a: a, b: b, c: c};
	});
var $author$project$Views$advisoryBanner = function (advs) {
	return $elm$core$List$isEmpty(advs) ? $elm$html$Html$text('') : A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('advisory-banner-wrap')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('container')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisory-banner-row')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('advisory-banner-pill')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('⚠ Security Advisories')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('advisory-banner-count')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										_Utils_ap(
											$elm$core$String$fromInt(
												$elm$core$List$length(advs)),
											($elm$core$List$length(advs) === 1) ? ' active advisory affects this seed:' : ' active advisories affect this seed:'))
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('advisory-banner-list')
							]),
						A2(
							$elm$core$List$map,
							function (a) {
								return A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('advisory-banner-item')
										]),
									_List_fromArray(
										[
											$author$project$Views$severityPill(a.eG),
											$elm$core$String$isEmpty(a.bQ) ? A2(
											$elm$html$Html$code,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('advisory-banner-versions')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(
													$author$project$Views$advisoryVersionRange(a))
												])) : A2(
											$elm$html$Html$span,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('advisory-banner-summary')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(
													a.bQ + (' (' + ($author$project$Views$advisoryVersionRange(a) + ')')))
												]))
										]));
							},
							advs))
					]))
			]));
};
var $elm$html$Html$Attributes$alt = $elm$html$Html$Attributes$stringProperty('alt');
var $elm$html$Html$aside = _VirtualDom_node('aside');
var $author$project$Views$bannerTierMeta = F3(
	function (proved, tier, label) {
		if ((!proved) || (tier === 'unproved_bin')) {
			return _Utils_Tuple2('banner-proof-badge banner-proof-warn', '⚠ Compiled · Unproved');
		} else {
			switch (tier) {
				case 'full_spec':
					return _Utils_Tuple2('banner-proof-badge banner-proof-full', '★ Fully Spec-Verified');
				case 'proof_root':
					return _Utils_Tuple2('banner-proof-badge banner-proof-root', '⊢ AnTT Proof Library');
				case 'verified_bin':
					return _Utils_Tuple2('banner-proof-badge banner-proof-full', '✓ Verified Binary');
				case 'partial_spec':
					return _Utils_Tuple2(
						'banner-proof-badge banner-proof-partial',
						$elm$core$String$isEmpty(label) ? '◐ Partial Spec' : ('◐ ' + label));
				case 'partial_functional':
					return _Utils_Tuple2('banner-proof-badge banner-proof-partial', '◐ Partial Functional Proofs');
				case 'total_safe':
					return _Utils_Tuple2('banner-proof-badge banner-proof-safe', '✓ Total & Panic-Free');
				default:
					return _Utils_Tuple2(
						'banner-proof-badge banner-proof-safe',
						$elm$core$String$isEmpty(label) ? '◈ Memory & Bounds Safe' : ('◈ ' + label));
			}
		}
	});
var $author$project$Types$SelectDetailTab = function (a) {
	return {$: 20, a: a};
};
var $author$project$Views$formatSpeedup = function (x) {
	return (x >= 1.0) ? ($author$project$Views$format2(x) + '× faster') : ($author$project$Views$format2(x) + '×');
};
var $author$project$Views$benchHighlightStrip = function (run) {
	var preview = A2(
		$elm$core$List$map,
		function (e) {
			var sp = function () {
				var _v0 = e.bN;
				if (!_v0.$) {
					var x = _v0.a;
					return (!$elm$core$String$isEmpty(e.aX)) ? (' (' + ($author$project$Views$formatSpeedup(x) + (' vs ' + (e.aX + ')')))) : (' (' + ($author$project$Views$formatSpeedup(x) + ')'));
				} else {
					return '';
				}
			}();
			return A2(
				$elm$html$Html$span,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('bench-pill')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$code,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text(e.bb)
							])),
						$elm$html$Html$text(
						': ' + ($author$project$Views$formatLatency(e.bt) + sp))
					]));
		},
		A2($elm$core$List$take, 3, run.aG));
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('bench-strip')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('bench-strip-left')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('bench-strip-title')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('⚡ Performance')
							])),
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('bench-strip-hw')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(run.bg + (' · ' + run.bf))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('bench-strip-pills')
							]),
						preview)
					])),
				A2(
				$elm$html$Html$button,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('cert-strip-link'),
						$elm$html$Html$Attributes$type_('button'),
						$elm$html$Html$Events$onClick(
						$author$project$Types$SelectDetailTab(2))
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('All benchmarks →')
					]))
			]));
};
var $author$project$Views$benchmarkEntryRow = function (e) {
	return A2(
		$elm$html$Html$tr,
		_List_Nil,
		_List_fromArray(
			[
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mono')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(e.bb)
					])),
				A2(
				$elm$html$Html$td,
				_List_Nil,
				_List_fromArray(
					[
						$elm$html$Html$text(
						$elm$core$String$isEmpty(e.bn) ? '—' : e.bn)
					])),
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mono')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						$author$project$Views$formatLatency(e.bt))
					])),
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mono')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						function () {
							var _v0 = e.bU;
							if (!_v0.$) {
								var mb = _v0.a;
								return $author$project$Views$formatThroughput(mb);
							} else {
								return '—';
							}
						}())
					])),
				A2(
				$elm$html$Html$td,
				_List_Nil,
				_List_fromArray(
					[
						function () {
						var _v1 = _Utils_Tuple2(
							e.bN,
							$elm$core$String$isEmpty(e.aX));
						if (!_v1.a.$) {
							if (!_v1.b) {
								var x = _v1.a.a;
								return A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class(
											(x >= 1.0) ? 'proof-inline proof-ok' : 'proof-inline proof-warn')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(
											$author$project$Views$formatSpeedup(x) + (' vs ' + e.aX))
										]));
							} else {
								var x = _v1.a.a;
								return A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('proof-inline proof-ok')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(
											$author$project$Views$formatSpeedup(x))
										]));
							}
						} else {
							return A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-cell')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										$elm$core$String$isEmpty(e.aX) ? '—' : e.aX)
									]));
						}
					}()
					]))
			]));
};
var $author$project$Views$benchmarkRunCard = function (run) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('panel bench-run-card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('bench-run-head')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('bench-hw-group')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('bench-hw-cpu')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(run.bg)
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('kind-pill kind-lib')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(run.bf)
									])),
								(run.dw > 0) ? A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('pkg-ver')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										$elm$core$String$fromInt(run.dw) + ' cores')
									])) : $elm$html$Html$text(''),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('pkg-ver')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(run.dx)
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('bench-meta-right')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-cell')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										'v' + (run.bJ + (' · @' + (run.bO + (' · ' + $author$project$Views$shortTimestamp(run.P))))))
									])),
								$elm$core$String$isEmpty(run.aF) ? $elm$html$Html$text('') : A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-cell mono')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										'rattle:' + A2($elm$core$String$left, 10, run.aF))
									]))
							]))
					])),
				$elm$core$String$isEmpty(run.dV) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('bench-notes')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(run.dV)
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('table-wrap')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$table,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('data-table')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$thead,
								_List_Nil,
								_List_fromArray(
									[
										A2(
										$elm$html$Html$tr,
										_List_Nil,
										_List_fromArray(
											[
												A2(
												$elm$html$Html$th,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Function')
													])),
												A2(
												$elm$html$Html$th,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Workload')
													])),
												A2(
												$elm$html$Html$th,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Latency')
													])),
												A2(
												$elm$html$Html$th,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Throughput')
													])),
												A2(
												$elm$html$Html$th,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('vs Baseline')
													]))
											]))
									])),
								A2(
								$elm$html$Html$tbody,
								_List_Nil,
								A2($elm$core$List$map, $author$project$Views$benchmarkEntryRow, run.aG))
							]))
					]))
			]));
};
var $author$project$Views$benchmarksPanel = F3(
	function (copiedCmd, d, runs) {
		var submitCmd = 'maraca bench --seed ' + (d.bs + ' --fn <function> --ns <ns_per_op> --publish');
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('bench-stack')
				]),
			_Utils_ap(
				$elm$core$List$isEmpty(runs) ? _List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h2,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel-h2')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Performance Benchmarks')
									])),
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-p')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('No hardware-tagged benchmarks have been submitted for '),
										A2(
										$elm$html$Html$code,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('md-inline-code')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(d.bs)
											])),
										$elm$html$Html$text(' yet. Run '),
										A2(
										$elm$html$Html$code,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('md-inline-code')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('maraca bench --publish')
											])),
										$elm$html$Html$text(' with your API token to share measured call latency and throughput on your hardware.')
									]))
							]))
					]) : A2($elm$core$List$map, $author$project$Views$benchmarkRunCard, runs),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h3,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel-h2')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Submit Benchmarks from Your Hardware')
									])),
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-p')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Authenticate once via '),
										A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$href('/tokens'),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo($author$project$Types$Account))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('API Tokens')
											])),
										$elm$html$Html$text(' ('),
										A2(
										$elm$html$Html$code,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('md-inline-code')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('maraca login')
											])),
										$elm$html$Html$text('), then publish measured per-function latency, throughput, and baseline comparisons tagged with your CPU, architecture, OS, and compiler SHA-256:')
									])),
								A2($author$project$Views$copySnippet, copiedCmd, submitCmd)
							]))
					])));
	});
var $author$project$Views$compactCertStrip = F3(
	function (isRoot, closure, v) {
		var ver = v.b_;
		var pkgCount = $elm$core$List$length(closure.cA);
		var _v0 = A3($author$project$Views$tierInlineMeta, ver.ay, ver.V, ver.ag);
		var tierCls = _v0.a;
		var tierShort = _v0.b;
		var tierTip = _v0.c;
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					ver.ay ? 'cert-strip' : 'cert-strip cert-strip-warn')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('cert-strip-items')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class(tierCls),
									$elm$html$Html$Attributes$title(tierTip)
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(tierShort)
								])),
							(ver.ay && (closure.b$ && (pkgCount > 1))) ? A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-strip-item')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$strong,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text(
											$elm$core$String$fromInt(pkgCount) + ('/' + $elm$core$String$fromInt(pkgCount)))
										])),
									$elm$html$Html$text(' pkgs same build')
								])) : ((ver.ay && (!closure.b$)) ? A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-strip-warn-label')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('! Closure Incomplete')
								])) : $elm$html$Html$text('')),
							(closure.bW > 0) ? A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-strip-item')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$strong,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text(
											$elm$core$String$fromInt(closure.bW))
										])),
									$elm$html$Html$text(' axioms')
								])) : $elm$html$Html$text(''),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-strip-item')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$strong,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text(
											$elm$core$String$fromInt(closure.fd))
										])),
									$elm$html$Html$text(' holes')
								])),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-strip-item')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$strong,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text(
											$elm$core$String$fromInt(ver.bT))
										])),
									$elm$html$Html$text(
									isRoot ? ' declarations' : ' tests')
								])),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-strip-item mono')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(
									'sha256:' + A2($elm$core$String$left, 10, ver.aF))
								]))
						])),
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('cert-strip-link'),
							$elm$html$Html$Attributes$type_('button'),
							$elm$html$Html$Events$onClick(
							$author$project$Types$SelectDetailTab(1))
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('What was proven →')
						]))
				]));
	});
var $author$project$Views$dependenciesPanel = F2(
	function (d, latest) {
		var deps = A2(
			$elm$core$Maybe$withDefault,
			_List_Nil,
			A2(
				$elm$core$Maybe$map,
				function ($) {
					return $.cW;
				},
				latest));
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$h2,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('panel-h2')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							'Direct Dependencies (' + ($elm$core$String$fromInt(
								$elm$core$List$length(deps)) + ')'))
						])),
					$elm$core$List$isEmpty(deps) ? A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('muted-p')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('This package has zero external dependencies.')
						])) : A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('dep-table')
						]),
					A2(
						$elm$core$List$map,
						function (dep) {
							return A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dep-table-row')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('pkg-name'),
												$elm$html$Html$Attributes$href(
												$author$project$Views$routeToHash(
													$author$project$Types$SeedDetail(dep.bs))),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo(
													$author$project$Types$SeedDetail(dep.bs)))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(dep.bs)
											])),
										A2(
										$elm$html$Html$span,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('pkg-ver')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(dep.b1)
											]))
									]));
						},
						deps)),
					A2(
					$elm$html$Html$h2,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('panel-h2 panel-h2-spaced')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							'Dependents (' + ($elm$core$String$fromInt(
								$elm$core$List$length(d.ev)) + ')'))
						])),
					$elm$core$List$isEmpty(d.ev) ? A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('muted-p')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('No published packages depend on this yet.')
						])) : A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('dep-table')
						]),
					A2(
						$elm$core$List$map,
						function (rev) {
							return A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dep-table-row')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('pkg-name'),
												$elm$html$Html$Attributes$href(
												$author$project$Views$routeToHash(
													$author$project$Types$SeedDetail(rev))),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo(
													$author$project$Types$SeedDetail(rev)))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(rev)
											]))
									]));
						},
						d.ev))
				]));
	});
var $elm$html$Html$dl = _VirtualDom_node('dl');
var $elm$core$List$drop = F2(
	function (n, list) {
		drop:
		while (true) {
			if (n <= 0) {
				return list;
			} else {
				if (!list.b) {
					return list;
				} else {
					var x = list.a;
					var xs = list.b;
					var $temp$n = n - 1,
						$temp$list = xs;
					n = $temp$n;
					list = $temp$list;
					continue drop;
				}
			}
		}
	});
var $author$project$Views$formatBytes = function (b) {
	return (_Utils_cmp(b, (1024 * 1024) * 1024) > -1) ? ($author$project$Views$trimFloat(((b / 1024) / 1024) / 1024) + ' GB') : ((_Utils_cmp(b, 1024 * 1024) > -1) ? ($author$project$Views$trimFloat((b / 1024) / 1024) + ' MB') : ((b >= 1024) ? ($author$project$Views$trimFloat(b / 1024) + ' KB') : ($elm$core$String$fromInt(b) + ' B')));
};
var $author$project$Views$formatCount = function (n) {
	return (n >= 1000000) ? ($author$project$Views$trimFloat(n / 1000000) + 'M') : ((n >= 1000) ? ($author$project$Views$trimFloat(n / 1000) + 'k') : $elm$core$String$fromInt(n));
};
var $author$project$Views$certCell = F2(
	function (k, v) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('cert-cell')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('cert-cell-k')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(k)
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('cert-cell-v')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(v)
						]))
				]));
	});
var $author$project$Views$proofInline = function (ver) {
	var axSuffix = (ver.aW > 0) ? (' · ' + ($elm$core$String$fromInt(ver.aW) + ' axioms')) : '';
	var _v0 = A3($author$project$Views$tierInlineMeta, ver.ay, ver.V, ver.ag);
	var cls = _v0.a;
	var shortLabel = _v0.b;
	var tip = _v0.c;
	var finalCls = (ver.aW > 0) ? 'proof-inline proof-axioms' : cls;
	return A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class(finalCls),
				$elm$html$Html$Attributes$title(tip)
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(
				_Utils_ap(shortLabel, axSuffix))
			]));
};
var $author$project$Views$proofTierBadge = function (ps) {
	var _v0 = function () {
		var _v1 = ps.V;
		switch (_v1) {
			case 'full_spec':
				return _Utils_Tuple2('proof-tier-pill proof-tier-functional', '★ ');
			case 'full_functional':
				return _Utils_Tuple2('proof-tier-pill proof-tier-functional', '★ ');
			case 'partial_spec':
				return _Utils_Tuple2('proof-tier-pill proof-tier-partial', '◐ ');
			case 'partial_functional':
				return _Utils_Tuple2('proof-tier-pill proof-tier-partial', '◐ ');
			case 'proof_root':
				return _Utils_Tuple2('proof-tier-pill proof-tier-root', '⊢ ');
			case 'total_safe':
				return _Utils_Tuple2('proof-tier-pill proof-tier-total', '✓ ');
			case 'verified_bin':
				return _Utils_Tuple2('proof-tier-pill proof-tier-functional', '✓ ');
			case 'unproved_bin':
				return _Utils_Tuple2('proof-tier-pill proof-tier-unproved', '⚠ ');
			default:
				return _Utils_Tuple2('proof-tier-pill proof-tier-io', '◈ ');
		}
	}();
	var cls = _v0.a;
	var icon = _v0.b;
	return A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class(cls)
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(
				_Utils_ap(icon, ps.ag))
			]));
};
var $author$project$Views$provenDetailsSection = function (iface) {
	var ps = iface.d8;
	return A2(
		$elm$html$Html$div,
		_List_Nil,
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('panel cert-panel')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-summary-head')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h2,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel-h2'),
										A2($elm$html$Html$Attributes$style, 'margin', '0')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('What Exactly Was Proven')
									])),
								$author$project$Views$proofTierBadge(ps)
							])),
						$elm$core$String$isEmpty(ps.d9) ? $elm$html$Html$text('') : A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-tier-expl')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(ps.d9)
							])),
						A2(
						$elm$html$Html$ul,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-guarantees-list')
							]),
						A2(
							$elm$core$List$map,
							function (g) {
								return A2(
									$elm$html$Html$li,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('proven-guarantee-item')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$span,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('proven-check')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('✓')
												])),
											A2(
											$elm$html$Html$span,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(g)
												]))
										]));
							},
							ps.dv)),
						($elm$core$List$isEmpty(ps.dU) && $elm$core$List$isEmpty(ps.fD)) ? $elm$html$Html$text('') : A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-scope-note')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('proven-scope-label')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Scope / Below Full Spec Compliance')
									])),
								A2(
								$elm$html$Html$ul,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('proven-not-list')
									]),
								_Utils_ap(
									A2(
										$elm$core$List$map,
										function (n) {
											return A2(
												$elm$html$Html$li,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('proven-not-item')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('proven-info-mark')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('ℹ')
															])),
														A2(
														$elm$html$Html$span,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(n)
															]))
													]));
										},
										ps.dU),
									A2(
										$elm$core$List$map,
										function (wf) {
											return A2(
												$elm$html$Html$li,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('proven-not-item')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('proven-info-mark')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('◐')
															])),
														A2(
														$elm$html$Html$span,
														_List_Nil,
														_List_fromArray(
															[
																A2(
																$elm$html$Html$code,
																_List_Nil,
																_List_fromArray(
																	[
																		$elm$html$Html$text(wf.bs)
																	])),
																$elm$html$Html$text(' [' + (wf.aH + (', ' + (wf.eW + (']: ' + wf.ek)))))
															]))
													]));
										},
										ps.fD)))
							]))
					])),
				$elm$core$List$isEmpty(ps.cI) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('panel cert-panel')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel-h2')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								'Proved Public Contracts (' + ($elm$core$String$fromInt(
									$elm$core$List$length(ps.cI)) + ')'))
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('side-note')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Every requires / ensures clause below was statically discharged by AnTT during sandboxed verification:')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-items-stack')
							]),
						A2(
							$elm$core$List$map,
							function (item) {
								return A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('proven-code-card')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('proven-code-file')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(item.aH)
												])),
											A2(
											$elm$html$Html$pre,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('proven-code-pre')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$code,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text(item.cV)
														]))
												]))
										]));
							},
							ps.cI))
					])),
				$elm$core$List$isEmpty(ps.eP) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('panel cert-panel')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel-h2')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								'AnTT Specifications & Theorems (' + ($elm$core$String$fromInt(
									$elm$core$List$length(ps.eP)) + ')'))
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('side-note')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Machine-checked AnTT definitions and theorems shipped in specs/*.antt:')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-items-stack')
							]),
						A2(
							$elm$core$List$map,
							function (item) {
								return A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('proven-code-card')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('proven-code-file')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(item.aH)
												])),
											A2(
											$elm$html$Html$pre,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('proven-code-pre')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$code,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text(item.cV)
														]))
												]))
										]));
							},
							ps.eP))
					]))
			]));
};
var $author$project$Views$fullCertificatePanel = F4(
	function (isRoot, closure, v, maybeIface) {
		var ver = v.b_;
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('panel cert-panel')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-panel-head')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$h2,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('panel-h2')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Formal Verification Certificate')
										])),
									$author$project$Views$proofInline(ver)
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('closure-banner')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$strong,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text('Compositional Closure Guarantee: ')
										])),
									$elm$html$Html$text(
									closure.b$ ? ('This package and every transitive dependency (' + ($elm$core$String$fromInt(
										$elm$core$List$length(closure.cA)) + (' total) were machine-checked under the identical ' + ((isRoot ? 'AnTT prover' : 'Stage-5 Rattle compiler') + ' binary with zero proof holes and zero interface skew.')))) : 'One or more transitive dependencies are missing, unproved, or were checked with a different compiler SHA-256.')
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('closure-pills')
								]),
							A2(
								$elm$core$List$map,
								function (pkg) {
									return A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('closure-pkg-pill'),
												$elm$html$Html$Attributes$href(
												$author$project$Views$routeToHash(
													$author$project$Types$SeedDetail(pkg))),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo(
													$author$project$Types$SeedDetail(pkg)))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('✓ ' + pkg)
											]));
								},
								closure.cA)),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-kv-grid')
								]),
							_List_fromArray(
								[
									A2(
									$author$project$Views$certCell,
									'Proof Tier',
									$elm$core$String$isEmpty(ver.ag) ? (ver.ay ? 'Memory & Bounds Safe' : 'Compiled (Unproved)') : ver.ag),
									A2(
									$author$project$Views$certCell,
									'Closure Verified Together',
									closure.b$ ? ('Yes (' + ($elm$core$String$fromInt(
										$elm$core$List$length(closure.cA)) + ' pkgs, same build)')) : 'No'),
									A2(
									$author$project$Views$certCell,
									'Unproved Modules',
									$elm$core$String$fromInt(ver.fp)),
									A2(
									$author$project$Views$certCell,
									'Proof Holes (Closure)',
									$elm$core$String$fromInt(closure.fd)),
									A2(
									$author$project$Views$certCell,
									'Unsafe / Extern FFI',
									$elm$core$String$fromInt(ver.fq) + (' unsafe · ' + ($elm$core$String$fromInt(ver.dg) + ' extern'))),
									A2(
									$author$project$Views$certCell,
									'Proof Mutation Check',
									(ver.dS > 0) ? ($elm$core$String$fromInt(ver.dQ) + ('/' + ($elm$core$String$fromInt(ver.dS) + (' killed' + ((ver.dR > 0) ? (' (' + ($elm$core$String$fromInt(ver.dR) + ' survived!)')) : ' ✓'))))) : 'Static + AnTT'),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('cert-cell')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('cert-cell-k')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Contract Uniqueness ('),
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$href('https://github.com/notrabbits/rattle-couplet'),
															$elm$html$Html$Attributes$target('_blank'),
															$elm$html$Html$Attributes$rel('noopener'),
															A2($elm$html$Html$Attributes$style, 'color', 'inherit'),
															A2($elm$html$Html$Attributes$style, 'text-decoration', 'underline')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Couplet')
														])),
													$elm$html$Html$text(')')
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('cert-cell-v')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(
													(ver.cO > 0) ? ('✘ ' + ($elm$core$String$fromInt(ver.cO) + ' WRITER\'S BLOCK (impossible)')) : ((ver.cN > 0) ? ('⚠ ' + ($elm$core$String$fromInt(ver.cN) + ' COUPLET (loose — blocks full_spec)')) : ((ver.cP > 0) ? ($elm$core$String$fromInt(ver.cP) + ('/' + ($elm$core$String$fromInt(ver.cM) + ' ONE-LINER ✓'))) : ((!$elm$core$String$isEmpty(ver.cQ)) ? ('Checked (v' + (ver.cQ + ', 0 loose) ✓')) : 'Required on next publish'))))
												]))
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('cert-cell')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('cert-cell-k')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Threat-Model Audit ('),
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$href('https://github.com/Krshs90/rattle-guard'),
															$elm$html$Html$Attributes$target('_blank'),
															$elm$html$Html$Attributes$rel('noopener'),
															A2($elm$html$Html$Attributes$style, 'color', 'inherit'),
															A2($elm$html$Html$Attributes$style, 'text-decoration', 'underline')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('rattle-guard')
														])),
													$elm$html$Html$text(')')
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('cert-cell-v')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(
													(ver.ef > 0) ? ('⚠ ' + ($elm$core$String$fromInt(ver.ef) + ' blocking finding(s) (blocks full_spec)')) : ((!$elm$core$String$isEmpty(ver.eg)) ? ('Clean (v' + (ver.eg + ', 0 Trojan/blocking) ✓')) : 'Checked on next publish'))
												]))
										])),
									A2(
									$author$project$Views$certCell,
									'antt-core Proved Kernel',
									ver.cK ? 'Rechecked ✓' : (isRoot ? 'Pending' : 'Rattle AnTT')),
									A2(
									$author$project$Views$certCell,
									isRoot ? 'Declarations Admitted' : 'Unit Tests Passed',
									$elm$core$String$fromInt(ver.bT)),
									A2(
									$author$project$Views$certCell,
									isRoot ? 'AnTT Modules' : 'Spec Files',
									$elm$core$String$fromInt(ver.eN)),
									A2(
									$author$project$Views$certCell,
									'Proof Files',
									$elm$core$String$fromInt(ver.d7)),
									A2(
									$author$project$Views$certCell,
									'Verified At',
									$author$project$Views$shortTimestamp(ver.fz))
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('cert-hashes')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('hash-row')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$span,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('hash-k')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(
													isRoot ? 'AnTT Prover SHA-256' : 'Rattle Compiler SHA-256')
												])),
											A2(
											$elm$html$Html$code,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('hash-v')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(ver.aF)
												]))
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('hash-row')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$span,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('hash-k')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Tarball SHA-256')
												])),
											A2(
											$elm$html$Html$code,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('hash-v')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(v.e_)
												]))
										]))
								]))
						])),
					function () {
					if (!maybeIface.$) {
						var iface = maybeIface.a;
						return $author$project$Views$provenDetailsSection(iface);
					} else {
						return $elm$html$Html$text('');
					}
				}()
				]));
	});
var $elm$html$Html$img = _VirtualDom_node('img');
var $author$project$Views$installCmdFor = F2(
	function (kind, name) {
		return (kind === 'root') ? ('maraca add --root ' + name) : ((kind === 'bin') ? ('maraca install ' + name) : ('maraca add ' + name));
	});
var $author$project$Views$kindPill = function (kind) {
	return (kind === 'root') ? A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('kind-pill kind-root')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text('root')
			])) : ((kind === 'bin') ? A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('kind-pill kind-bin')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text('program')
			])) : A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('kind-pill kind-lib')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text('seed')
			])));
};
var $elm$html$Html$dd = _VirtualDom_node('dd');
var $elm$html$Html$dt = _VirtualDom_node('dt');
var $author$project$Views$metaRow = F2(
	function (k, v) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('meta-dl-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$dt,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(k)
						])),
					A2(
					$elm$html$Html$dd,
					_List_Nil,
					_List_fromArray(
						[
							$elm$html$Html$text(v)
						]))
				]));
	});
var $author$project$Types$ToggleClaimPanel = {$: 21};
var $elm$html$Html$h4 = _VirtualDom_node('h4');
var $elm$core$String$dropRight = F2(
	function (n, string) {
		return (n < 1) ? string : A3($elm$core$String$slice, 0, -n, string);
	});
var $elm$core$String$endsWith = _String_endsWith;
var $author$project$Views$mirroredGitHubSlug = function (d) {
	var trimmed = $elm$core$String$trim(d.aN);
	var cleaned = A2($elm$core$String$endsWith, '.git', trimmed) ? A2($elm$core$String$dropRight, 4, trimmed) : (A2($elm$core$String$endsWith, '/', trimmed) ? A2($elm$core$String$dropRight, 1, trimmed) : trimmed);
	if ((d.bv === 'maraca-official') && (A2($elm$core$String$startsWith, 'https://github.com/', cleaned) && (!A2($elm$core$String$startsWith, 'https://github.com/apenugon/', cleaned)))) {
		var slug = A2(
			$elm$core$String$dropLeft,
			$elm$core$String$length('https://github.com/'),
			cleaned);
		return A2($elm$core$String$contains, '/', slug) ? $elm$core$Maybe$Just(slug) : $elm$core$Maybe$Nothing;
	} else {
		return $elm$core$Maybe$Nothing;
	}
};
var $author$project$Views$mirrorClaimBanner = F2(
	function (model, d) {
		var _v0 = $author$project$Views$mirroredGitHubSlug(d);
		if (_v0.$ === 1) {
			return $elm$html$Html$text('');
		} else {
			var slug = _v0.a;
			var issueUrl = 'https://github.com/apenugon/maraca-registry/issues/new?title=' + ($elm$url$Url$percentEncode('[Claim / Removal] ' + (d.bs + (' (' + (slug + ')')))) + ('&body=' + $elm$url$Url$percentEncode('Upstream repository: https://github.com/' + (slug + ('\nSeed on maraca.dev: https://maraca.dev/#/seeds/' + (d.bs + '\n\nRequest (claim ownership / transfer to maraca.dev username / remove mirror):'))))));
			return A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mirror-banner-wrap')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('container')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('mirror-banner-row')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('mirror-banner-left')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('mirror-pill')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('GitHub Mirror')
													])),
												A2(
												$elm$html$Html$span,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Indexed & sandbox-verified from '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href(d.aN),
																$elm$html$Html$Attributes$target('_blank'),
																$elm$html$Html$Attributes$class('inline-link')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(slug)
															])),
														$elm$html$Html$text(' with unmodified proofs — not submitted by its author.')
													]))
											])),
										A2(
										$elm$html$Html$button,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('mirror-claim-btn'),
												$elm$html$Html$Attributes$type_('button'),
												$elm$html$Html$Events$onClick($author$project$Types$ToggleClaimPanel)
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(
												model.aA ? 'Hide claim options' : 'Author? Claim or remove')
											]))
									])),
								model.aA ? A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('mirror-claim-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('mirror-claim-grid')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('mirror-claim-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$h4,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('1. Instant cryptographic claim via GitHub Actions OIDC')
															])),
														A2(
														$elm$html$Html$p,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('No login, API token, or admin approval needed. Add '),
																A2(
																$elm$html$Html$code,
																_List_Nil,
																_List_fromArray(
																	[
																		$elm$html$Html$text('apenugon/setup-maraca@v1')
																	])),
																$elm$html$Html$text(' with '),
																A2(
																$elm$html$Html$code,
																_List_Nil,
																_List_fromArray(
																	[
																		$elm$html$Html$text('id-token: write')
																	])),
																$elm$html$Html$text(' in '),
																A2(
																$elm$html$Html$code,
																_List_Nil,
																_List_fromArray(
																	[
																		$elm$html$Html$text(slug)
																	])),
																$elm$html$Html$text(' (or run '),
																A2(
																$elm$html$Html$code,
																_List_Nil,
																_List_fromArray(
																	[
																		$elm$html$Html$text('maraca init --ci && maraca publish --oidc')
																	])),
																$elm$html$Html$text('). maraca.dev verifies GitHub\'s RS256 OIDC signature, transfers ownership to your repo automatically, and logs it in the signed transparency log.')
															])),
														A2($author$project$Views$copySnippet, model.a2, 'uses: apenugon/setup-maraca@v1  # with: run-publish-oidc: true'),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																A2($elm$html$Html$Attributes$style, 'margin-top', '8px')
															]),
														_List_fromArray(
															[
																A2($author$project$Views$copySnippet, model.a2, 'maraca init --ci && maraca publish --oidc')
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('mirror-claim-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$h4,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('2. Transfer to an account or request removal')
															])),
														A2(
														$elm$html$Html$p,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Prefer to manage '),
																A2(
																$elm$html$Html$code,
																_List_Nil,
																_List_fromArray(
																	[
																		$elm$html$Html$text(d.bs)
																	])),
																$elm$html$Html$text(' under a maraca.dev user account, or want this mirror taken down immediately? Open a 1-click request from your GitHub account.')
															])),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('btn-secondary-full'),
																$elm$html$Html$Attributes$href(issueUrl),
																$elm$html$Html$Attributes$target('_blank')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Open claim / removal request on GitHub ↗')
															]))
													]))
											]))
									])) : $elm$html$Html$text('')
							]))
					]));
		}
	});
var $author$project$Views$provenSummaryCard = function (iface) {
	var ps = iface.d8;
	var specCount = $elm$core$List$length(ps.eP);
	var contractCount = $elm$core$List$length(ps.cI);
	var inspectLabel = ((contractCount > 0) && (specCount > 0)) ? ('Inspect ' + ($elm$core$String$fromInt(contractCount) + (' contracts & ' + ($elm$core$String$fromInt(specCount) + ' specs →')))) : ((contractCount > 0) ? ('Inspect ' + ($elm$core$String$fromInt(contractCount) + ' proved contracts →')) : ((specCount > 0) ? ('Inspect ' + ($elm$core$String$fromInt(specCount) + ' AnTT specs →')) : 'Full proofs & certificate →'));
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('panel proven-summary-panel')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('proven-summary-head')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-title-group')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h3,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('proven-summary-title')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('What Is Proven')
									])),
								$author$project$Views$proofTierBadge(ps)
							])),
						A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('cert-strip-link'),
								$elm$html$Html$Attributes$type_('button'),
								$elm$html$Html$Events$onClick(
								$author$project$Types$SelectDetailTab(1))
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(inspectLabel)
							]))
					])),
				$elm$core$String$isEmpty(ps.d9) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$p,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('proven-tier-expl')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(ps.d9)
					])),
				A2(
				$elm$html$Html$ul,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('proven-guarantees-list')
					]),
				A2(
					$elm$core$List$map,
					function (g) {
						return A2(
							$elm$html$Html$li,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('proven-guarantee-item')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('proven-check')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('✓')
										])),
									A2(
									$elm$html$Html$span,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text(g)
										]))
								]));
					},
					ps.dv)),
				($elm$core$List$isEmpty(ps.dU) && $elm$core$List$isEmpty(ps.fD)) ? $elm$html$Html$text('') : A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('proven-scope-note')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-scope-label')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Scope / Below Full Spec Compliance')
							])),
						A2(
						$elm$html$Html$ul,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('proven-not-list')
							]),
						_Utils_ap(
							A2(
								$elm$core$List$map,
								function (n) {
									return A2(
										$elm$html$Html$li,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('proven-not-item')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('proven-info-mark')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('ℹ')
													])),
												A2(
												$elm$html$Html$span,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text(n)
													]))
											]));
								},
								ps.dU),
							A2(
								$elm$core$List$map,
								function (wf) {
									return A2(
										$elm$html$Html$li,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('proven-not-item')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('proven-info-mark')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('◐')
													])),
												A2(
												$elm$html$Html$span,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(wf.bs)
															])),
														$elm$html$Html$text(' (' + (wf.eW + ('): ' + wf.ek)))
													]))
											]));
								},
								A2($elm$core$List$take, 8, ps.fD))))
					]))
			]));
};
var $elm$core$String$lines = _String_lines;
var $elm$html$Html$blockquote = _VirtualDom_node('blockquote');
var $author$project$Views$isTableSeparator = function (s) {
	return A2($elm$core$String$contains, '-', s) && (A2($elm$core$String$contains, '|', s) && A2(
		$elm$core$String$all,
		function (c) {
			return (c === '|') || ((c === '-') || ((c === ':') || (c === ' ')));
		},
		s));
};
var $author$project$Views$isTableHeader = F2(
	function (line, rest) {
		return A2($elm$core$String$contains, '|', line) && function () {
			if (rest.b) {
				var sep = rest.a;
				return $author$project$Views$isTableSeparator(
					$elm$core$String$trim(sep));
			} else {
				return false;
			}
		}();
	});
var $author$project$Views$pullCode = F2(
	function (lines, acc) {
		pullCode:
		while (true) {
			if (!lines.b) {
				return _Utils_Tuple2(
					$elm$core$List$reverse(acc),
					_List_Nil);
			} else {
				var l = lines.a;
				var rest = lines.b;
				if (A2(
					$elm$core$String$startsWith,
					'```',
					$elm$core$String$trim(l))) {
					return _Utils_Tuple2(
						$elm$core$List$reverse(acc),
						rest);
				} else {
					var $temp$lines = rest,
						$temp$acc = A2($elm$core$List$cons, l, acc);
					lines = $temp$lines;
					acc = $temp$acc;
					continue pullCode;
				}
			}
		}
	});
var $author$project$Views$pullList = F2(
	function (lines, acc) {
		pullList:
		while (true) {
			if (!lines.b) {
				return _Utils_Tuple2(
					$elm$core$List$reverse(acc),
					_List_Nil);
			} else {
				var l = lines.a;
				var rest = lines.b;
				var t = $elm$core$String$trim(l);
				if (A2($elm$core$String$startsWith, '- ', t) || A2($elm$core$String$startsWith, '* ', t)) {
					var $temp$lines = rest,
						$temp$acc = A2(
						$elm$core$List$cons,
						A2($elm$core$String$dropLeft, 2, t),
						acc);
					lines = $temp$lines;
					acc = $temp$acc;
					continue pullList;
				} else {
					return _Utils_Tuple2(
						$elm$core$List$reverse(acc),
						lines);
				}
			}
		}
	});
var $author$project$Views$pullPara = F2(
	function (lines, acc) {
		pullPara:
		while (true) {
			if (!lines.b) {
				return _Utils_Tuple2(
					$elm$core$List$reverse(acc),
					_List_Nil);
			} else {
				var l = lines.a;
				var rest = lines.b;
				var t = $elm$core$String$trim(l);
				if ($elm$core$String$isEmpty(t) || (A2($elm$core$String$startsWith, '#', t) || (A2($elm$core$String$startsWith, '```', t) || (A2($elm$core$String$startsWith, '- ', t) || (A2($elm$core$String$startsWith, '* ', t) || (A2($elm$core$String$startsWith, '> ', t) || A2($author$project$Views$isTableHeader, t, rest))))))) {
					return _Utils_Tuple2(
						$elm$core$List$reverse(acc),
						lines);
				} else {
					var $temp$lines = rest,
						$temp$acc = A2($elm$core$List$cons, t, acc);
					lines = $temp$lines;
					acc = $temp$acc;
					continue pullPara;
				}
			}
		}
	});
var $author$project$Views$pullQuote = F2(
	function (lines, acc) {
		pullQuote:
		while (true) {
			if (!lines.b) {
				return _Utils_Tuple2(
					$elm$core$List$reverse(acc),
					_List_Nil);
			} else {
				var l = lines.a;
				var rest = lines.b;
				var t = $elm$core$String$trim(l);
				if (A2($elm$core$String$startsWith, '> ', t)) {
					var $temp$lines = rest,
						$temp$acc = A2(
						$elm$core$List$cons,
						A2($elm$core$String$dropLeft, 2, t),
						acc);
					lines = $temp$lines;
					acc = $temp$acc;
					continue pullQuote;
				} else {
					return _Utils_Tuple2(
						$elm$core$List$reverse(acc),
						lines);
				}
			}
		}
	});
var $author$project$Views$pullTableRows = F2(
	function (lines, acc) {
		pullTableRows:
		while (true) {
			if (!lines.b) {
				return _Utils_Tuple2(
					$elm$core$List$reverse(acc),
					_List_Nil);
			} else {
				var l = lines.a;
				var rest = lines.b;
				var t = $elm$core$String$trim(l);
				if ($elm$core$String$isEmpty(t) || (!A2($elm$core$String$contains, '|', t))) {
					return _Utils_Tuple2(
						$elm$core$List$reverse(acc),
						lines);
				} else {
					var $temp$lines = rest,
						$temp$acc = A2($elm$core$List$cons, t, acc);
					lines = $temp$lines;
					acc = $temp$acc;
					continue pullTableRows;
				}
			}
		}
	});
var $author$project$Views$renderLinks = function (str) {
	var _v0 = A2($elm$core$String$indexes, '](', str);
	if (!_v0.b) {
		return _List_fromArray(
			[
				$elm$html$Html$text(str)
			]);
	} else {
		var midIdx = _v0.a;
		var beforeMid = A2($elm$core$String$left, midIdx, str);
		var afterMid = A2($elm$core$String$dropLeft, midIdx + 2, str);
		var _v1 = $elm$core$List$reverse(
			A2($elm$core$String$indexes, '[', beforeMid));
		if (_v1.b) {
			var openIdx = _v1.a;
			var _v2 = A2($elm$core$String$indexes, ')', afterMid);
			if (_v2.b) {
				var closeIdx = _v2.a;
				var url = A2($elm$core$String$left, closeIdx, afterMid);
				var suffix = A2($elm$core$String$dropLeft, closeIdx + 1, afterMid);
				var prefix = A2($elm$core$String$left, openIdx, beforeMid);
				var label = A2($elm$core$String$dropLeft, openIdx + 1, beforeMid);
				var linkNode = (A2($elm$core$String$startsWith, 'http://', url) || A2($elm$core$String$startsWith, 'https://', url)) ? A2(
					$elm$html$Html$a,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$href(url),
							$elm$html$Html$Attributes$target('_blank')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(label)
						])) : $elm$html$Html$text('[' + (label + ('](' + (url + ')'))));
				return _Utils_ap(
					$elm$core$String$isEmpty(prefix) ? _List_Nil : _List_fromArray(
						[
							$elm$html$Html$text(prefix)
						]),
					A2(
						$elm$core$List$cons,
						linkNode,
						$author$project$Views$renderLinks(suffix)));
			} else {
				return _List_fromArray(
					[
						$elm$html$Html$text(str)
					]);
			}
		} else {
			return _List_fromArray(
				[
					$elm$html$Html$text(str)
				]);
		}
	}
};
var $author$project$Views$renderBold = F2(
	function (parts, inBold) {
		if (!parts.b) {
			return _List_Nil;
		} else {
			var part = parts.a;
			var rest = parts.b;
			return inBold ? A2(
				$elm$core$List$cons,
				A2(
					$elm$html$Html$strong,
					_List_Nil,
					$author$project$Views$renderLinks(part)),
				A2($author$project$Views$renderBold, rest, false)) : _Utils_ap(
				$author$project$Views$renderLinks(part),
				A2($author$project$Views$renderBold, rest, true));
		}
	});
var $author$project$Views$renderInlineCode = F2(
	function (parts, inCode) {
		if (!parts.b) {
			return _List_Nil;
		} else {
			var part = parts.a;
			var rest = parts.b;
			return inCode ? A2(
				$elm$core$List$cons,
				A2(
					$elm$html$Html$code,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('md-inline-code')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(part)
						])),
				A2($author$project$Views$renderInlineCode, rest, false)) : _Utils_ap(
				A2(
					$author$project$Views$renderBold,
					A2($elm$core$String$split, '**', part),
					false),
				A2($author$project$Views$renderInlineCode, rest, true));
		}
	});
var $author$project$Views$renderInline = function (str) {
	return A2(
		$author$project$Views$renderInlineCode,
		A2($elm$core$String$split, '`', str),
		false);
};
var $author$project$Views$splitTableRow = function (row) {
	var trimmed = $elm$core$String$trim(row);
	var noLead = A2($elm$core$String$startsWith, '|', trimmed) ? A2($elm$core$String$dropLeft, 1, trimmed) : trimmed;
	var noTrail = A2($elm$core$String$endsWith, '|', noLead) ? A2($elm$core$String$dropRight, 1, noLead) : noLead;
	return A2(
		$elm$core$List$map,
		$elm$core$String$trim,
		A2($elm$core$String$split, '|', noTrail));
};
var $author$project$Views$parseBlocks = F2(
	function (lines, acc) {
		parseBlocks:
		while (true) {
			if (!lines.b) {
				return $elm$core$List$reverse(acc);
			} else {
				var line = lines.a;
				var rest = lines.b;
				var t = $elm$core$String$trim(line);
				if (A2($elm$core$String$startsWith, '```', t)) {
					var _v1 = A2($author$project$Views$pullCode, rest, _List_Nil);
					var codeLines = _v1.a;
					var after = _v1.b;
					var $temp$lines = after,
						$temp$acc = A2(
						$elm$core$List$cons,
						A2(
							$elm$html$Html$pre,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('md-code')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$code,
									_List_Nil,
									_List_fromArray(
										[
											$elm$html$Html$text(
											A2($elm$core$String$join, '\n', codeLines))
										]))
								])),
						acc);
					lines = $temp$lines;
					acc = $temp$acc;
					continue parseBlocks;
				} else {
					if (A2($elm$core$String$startsWith, '### ', t)) {
						var $temp$lines = rest,
							$temp$acc = A2(
							$elm$core$List$cons,
							A2(
								$elm$html$Html$h3,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('md-h3')
									]),
								$author$project$Views$renderInline(
									A2($elm$core$String$dropLeft, 4, t))),
							acc);
						lines = $temp$lines;
						acc = $temp$acc;
						continue parseBlocks;
					} else {
						if (A2($elm$core$String$startsWith, '## ', t)) {
							var $temp$lines = rest,
								$temp$acc = A2(
								$elm$core$List$cons,
								A2(
									$elm$html$Html$h2,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('md-h2')
										]),
									$author$project$Views$renderInline(
										A2($elm$core$String$dropLeft, 3, t))),
								acc);
							lines = $temp$lines;
							acc = $temp$acc;
							continue parseBlocks;
						} else {
							if (A2($elm$core$String$startsWith, '# ', t)) {
								var $temp$lines = rest,
									$temp$acc = A2(
									$elm$core$List$cons,
									A2(
										$elm$html$Html$h1,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('md-h1')
											]),
										$author$project$Views$renderInline(
											A2($elm$core$String$dropLeft, 2, t))),
									acc);
								lines = $temp$lines;
								acc = $temp$acc;
								continue parseBlocks;
							} else {
								if (A2($elm$core$String$startsWith, '- ', t) || A2($elm$core$String$startsWith, '* ', t)) {
									var _v2 = A2(
										$author$project$Views$pullList,
										rest,
										_List_fromArray(
											[
												A2($elm$core$String$dropLeft, 2, t)
											]));
									var items = _v2.a;
									var after = _v2.b;
									var $temp$lines = after,
										$temp$acc = A2(
										$elm$core$List$cons,
										A2(
											$elm$html$Html$ul,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('md-ul')
												]),
											A2(
												$elm$core$List$map,
												function (i) {
													return A2(
														$elm$html$Html$li,
														_List_Nil,
														$author$project$Views$renderInline(i));
												},
												items)),
										acc);
									lines = $temp$lines;
									acc = $temp$acc;
									continue parseBlocks;
								} else {
									if (A2($elm$core$String$startsWith, '> ', t)) {
										var _v3 = A2(
											$author$project$Views$pullQuote,
											rest,
											_List_fromArray(
												[
													A2($elm$core$String$dropLeft, 2, t)
												]));
										var quoteLines = _v3.a;
										var after = _v3.b;
										var $temp$lines = after,
											$temp$acc = A2(
											$elm$core$List$cons,
											A2(
												$elm$html$Html$blockquote,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('md-quote')
													]),
												$author$project$Views$renderInline(
													A2($elm$core$String$join, ' ', quoteLines))),
											acc);
										lines = $temp$lines;
										acc = $temp$acc;
										continue parseBlocks;
									} else {
										if (A2($author$project$Views$isTableHeader, t, rest)) {
											var headers = $author$project$Views$splitTableRow(t);
											var _v4 = A2(
												$author$project$Views$pullTableRows,
												A2($elm$core$List$drop, 1, rest),
												_List_Nil);
											var bodyRows = _v4.a;
											var after = _v4.b;
											var $temp$lines = after,
												$temp$acc = A2(
												$elm$core$List$cons,
												A2(
													$elm$html$Html$div,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('table-wrap')
														]),
													_List_fromArray(
														[
															A2(
															$elm$html$Html$table,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('md-table')
																]),
															_List_fromArray(
																[
																	A2(
																	$elm$html$Html$thead,
																	_List_Nil,
																	_List_fromArray(
																		[
																			A2(
																			$elm$html$Html$tr,
																			_List_Nil,
																			A2(
																				$elm$core$List$map,
																				function (h) {
																					return A2(
																						$elm$html$Html$th,
																						_List_Nil,
																						$author$project$Views$renderInline(h));
																				},
																				headers))
																		])),
																	A2(
																	$elm$html$Html$tbody,
																	_List_Nil,
																	A2(
																		$elm$core$List$map,
																		function (row) {
																			return A2(
																				$elm$html$Html$tr,
																				_List_Nil,
																				A2(
																					$elm$core$List$map,
																					function (cell) {
																						return A2(
																							$elm$html$Html$td,
																							_List_Nil,
																							$author$project$Views$renderInline(cell));
																					},
																					$author$project$Views$splitTableRow(row)));
																		},
																		bodyRows))
																]))
														])),
												acc);
											lines = $temp$lines;
											acc = $temp$acc;
											continue parseBlocks;
										} else {
											if ($elm$core$String$isEmpty(t)) {
												var $temp$lines = rest,
													$temp$acc = acc;
												lines = $temp$lines;
												acc = $temp$acc;
												continue parseBlocks;
											} else {
												var _v5 = A2(
													$author$project$Views$pullPara,
													rest,
													_List_fromArray(
														[t]));
												var paraLines = _v5.a;
												var after = _v5.b;
												var $temp$lines = after,
													$temp$acc = A2(
													$elm$core$List$cons,
													A2(
														$elm$html$Html$p,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('md-p')
															]),
														$author$project$Views$renderInline(
															A2($elm$core$String$join, ' ', paraLines))),
													acc);
												lines = $temp$lines;
												acc = $temp$acc;
												continue parseBlocks;
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	});
var $elm$core$String$replace = F3(
	function (before, after, string) {
		return A2(
			$elm$core$String$join,
			after,
			A2($elm$core$String$split, before, string));
	});
var $author$project$Views$renderMarkdown = function (md) {
	return A2(
		$author$project$Views$parseBlocks,
		$elm$core$String$lines(
			A3($elm$core$String$replace, '\r\n', '\n', md)),
		_List_Nil);
};
var $elm$virtual_dom$VirtualDom$node = function (tag) {
	return _VirtualDom_node(
		_VirtualDom_noScript(tag));
};
var $elm$html$Html$node = $elm$virtual_dom$VirtualDom$node;
var $author$project$Views$scoreDimRow = F2(
	function (label, dim) {
		var pct = (dim.dJ <= 0) ? 0 : A2($elm$core$Basics$min, 100, ((dim.W * 100) / dim.dJ) | 0);
		var fillCls = (pct >= 80) ? 'score-dim-fill' : ((pct >= 45) ? 'score-dim-fill score-dim-fill-mid' : 'score-dim-fill score-dim-fill-low');
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('score-dim-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('score-dim-head')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$span,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text(label)
								])),
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('mono')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(
									$elm$core$String$fromInt(dim.W) + ('/' + $elm$core$String$fromInt(dim.dJ)))
								]))
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('score-dim-track')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class(fillCls),
									A2(
									$elm$html$Html$Attributes$style,
									'width',
									$elm$core$String$fromInt(pct) + '%')
								]),
							_List_Nil)
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('score-dim-summary')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(dim.bQ)
						]))
				]));
	});
var $author$project$Views$scoreBreakdownSideCard = function (sc) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('side-card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$h3,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('side-title')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Quality Score')
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('score-card-top')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('score-card-total')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								$author$project$Views$formatScoreTenths(sc.X)),
								A3(
								$elm$html$Html$node,
								'small',
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text(
										'/' + $elm$core$String$fromInt(sc.dL))
									]))
							])),
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class(
								'score-pill ' + $author$project$Views$scoreGradeClass(sc.aI))
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Grade ' + sc.aI)
							]))
					])),
				A2($author$project$Views$scoreDimRow, 'Verification', sc.cZ.b_),
				A2($author$project$Views$scoreDimRow, 'Audit & Closure', sc.cZ.cl),
				A2($author$project$Views$scoreDimRow, 'Rigor & Benchmarks', sc.cZ.ex),
				A2($author$project$Views$scoreDimRow, 'Ecosystem', sc.cZ.c3)
			]));
};
var $elm$html$Html$section = _VirtualDom_node('section');
var $elm$html$Html$Attributes$src = function (url) {
	return A2(
		$elm$html$Html$Attributes$stringProperty,
		'src',
		_VirtualDom_noJavaScriptOrHtmlUri(url));
};
var $author$project$Views$tabBtn = F3(
	function (active, target, label) {
		return A2(
			$elm$html$Html$button,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					'tab-btn' + (_Utils_eq(active, target) ? ' tab-btn-active' : '')),
					$elm$html$Html$Attributes$type_('button'),
					$elm$html$Html$Events$onClick(
					$author$project$Types$SelectDetailTab(target))
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(label)
				]));
	});
var $author$project$Types$DiffFromChanged = function (a) {
	return {$: 58, a: a};
};
var $author$project$Types$DiffToChanged = function (a) {
	return {$: 59, a: a};
};
var $author$project$Views$diffCliCommand = F3(
	function (seed, fromV, toV) {
		return 'maraca diff --remote ' + (seed + (' ' + (fromV + (' ' + toV))));
	});
var $author$project$Views$diffJsonHref = F3(
	function (seed, fromV, toV) {
		return '/api/v1/seeds/' + (seed + ('/diff?from=' + (fromV + ('&to=' + toV))));
	});
var $author$project$Views$diffDeltaChip = F2(
	function (label, delta) {
		return A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					'vd-delta ' + ((delta > 0) ? 'vd-delta-up' : ((delta < 0) ? 'vd-delta-down' : 'vd-delta-zero')))
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(
					label + (' ' + ((delta > 0) ? ('+' + $elm$core$String$fromInt(delta)) : $elm$core$String$fromInt(delta))))
				]));
	});
var $author$project$Views$diffDlRow = F3(
	function (label, value, changed) {
		return $elm$core$String$isEmpty(value) ? $elm$html$Html$text('') : A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-dl-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-dl-label')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(label)
						])),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class(
							changed ? 'vd-dl-value vd-dl-changed' : 'vd-dl-value')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(value)
						]))
				]));
	});
var $author$project$Views$diffFnList = F2(
	function (fns, emptyLabel) {
		return $elm$core$List$isEmpty(fns) ? A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-none')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(emptyLabel)
				])) : A2(
			$elm$html$Html$ul,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-fn-list')
				]),
			A2(
				$elm$core$List$map,
				function (f) {
					return A2(
						$elm$html$Html$li,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('mono')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(f)
							]));
				},
				fns));
	});
var $author$project$Views$diffSubhead = function (label) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('vd-subhead')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text(label)
			]));
};
var $author$project$Views$diffCapabilitiesColumn = function (cap) {
	var escalation = (cap.cv || cap.fi) ? A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('vd-flag vd-flag-risk')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text('escalated')
			])) : A2(
		$elm$html$Html$span,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('vd-flag vd-flag-ok')
			]),
		_List_fromArray(
			[
				$elm$html$Html$text('stable')
			]));
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('vd-column')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('vd-column-head')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Capabilities'),
						escalation
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('vd-dl')
					]),
				_List_fromArray(
					[
						A3(
						$author$project$Views$diffDlRow,
						'Pure / confined',
						(cap.$7 ? 'confined' : 'not confined') + (' → ' + (cap.e1 ? 'confined' : 'not confined')),
						cap.$7 && (!cap.e1)),
						A3(
						$author$project$Views$diffDlRow,
						'Transitive pure / confined',
						(cap.dr ? 'confined' : 'not confined') + (' → ' + (cap.e4 ? 'confined' : 'not confined')),
						cap.dr && (!cap.e4))
					])),
				$author$project$Views$diffSubhead('Added #[unconfined]'),
				A2($author$project$Views$diffFnList, cap.cc, 'none added'),
				$author$project$Views$diffSubhead('Removed #[unconfined]'),
				A2($author$project$Views$diffFnList, cap.et, 'none removed'),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('vd-deltas')
					]),
				_List_fromArray(
					[
						A2($author$project$Views$diffDeltaChip, 'unconfined', cap.fm),
						A2($author$project$Views$diffDeltaChip, 'unsafe', cap.fr),
						A2($author$project$Views$diffDeltaChip, 'extern', cap.df),
						A2($author$project$Views$diffDeltaChip, 'foreign files', cap.dl)
					]))
			]));
};
var $author$project$Views$diffFnChangeList = F2(
	function (changes, emptyLabel) {
		return $elm$core$List$isEmpty(changes) ? A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-none')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(emptyLabel)
				])) : A2(
			$elm$html$Html$ul,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-fn-list')
				]),
			A2(
				$elm$core$List$map,
				function (c) {
					return A2(
						$elm$html$Html$li,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('mono vd-fn-name')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(c.bs)
									])),
								$elm$html$Html$text(
								$elm$core$List$isEmpty(c.el) ? '' : (' — ' + A2($elm$core$String$join, '; ', c.el)))
							]));
				},
				changes));
	});
var $author$project$Views$diffStat = F3(
	function (label, count, cls) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-stat')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-stat-num ' + cls)
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(
							$elm$core$String$fromInt(count))
						])),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-stat-label')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(label)
						]))
				]));
	});
var $author$project$Views$diffContractsColumn = function (con) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('vd-column')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('vd-column-head')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text('Contracts'),
						con.cJ ? A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('vd-flag vd-flag-risk')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('weakened')
							])) : A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('vd-flag vd-flag-ok')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('holding')
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('vd-stat-row')
					]),
				_List_fromArray(
					[
						A3($author$project$Views$diffStat, 'Unchanged', con.fl, 'vd-stat-ok'),
						A3(
						$author$project$Views$diffStat,
						'Added',
						$elm$core$List$length(con.cb),
						'vd-stat-ok'),
						A3(
						$author$project$Views$diffStat,
						'Removed',
						$elm$core$List$length(con.es),
						$elm$core$List$isEmpty(con.es) ? 'vd-stat-ok' : 'vd-stat-risk')
					])),
				$author$project$Views$diffSubhead('Weakened'),
				A2($author$project$Views$diffFnChangeList, con.fE, 'none'),
				$author$project$Views$diffSubhead('Strengthened'),
				A2($author$project$Views$diffFnChangeList, con.eX, 'none')
			]));
};
var $elm$core$Basics$abs = function (n) {
	return (n < 0) ? (-n) : n;
};
var $author$project$Views$diffMetaDepsColumn = F2(
	function (deps, meta) {
		var sizeArrow = (meta.eK > 0) ? ('+' + $author$project$Views$formatBytes(meta.eK)) : ((meta.eK < 0) ? ('-' + $author$project$Views$formatBytes(
			$elm$core$Basics$abs(meta.eK))) : '±0 B');
		var depChanges = ($elm$core$List$length(deps.ca) + $elm$core$List$length(deps.er)) + $elm$core$List$length(deps.cz);
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-column')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-column-head')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Metadata & Dependencies'),
							((!depChanges) && ((!meta.fx) && (!meta.dI))) ? A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('vd-flag vd-flag-ok')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('stable')
								])) : A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('vd-flag vd-flag-warn')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('changed')
								]))
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-dl')
						]),
					_List_fromArray(
						[
							A3(
							$author$project$Views$diffDlRow,
							'Verification',
							meta.ds + (' → ' + (meta.e5 + (meta.fx ? ' (regressed)' : ''))),
							!_Utils_eq(meta.ds, meta.e5)),
							A3(
							$author$project$Views$diffDlRow,
							'Couplet',
							meta.dm + (' → ' + meta.e$),
							!_Utils_eq(meta.dm, meta.e$)),
							A3(
							$author$project$Views$diffDlRow,
							'Rattle-guard',
							meta.dp + (' → ' + meta.e2),
							!_Utils_eq(meta.dp, meta.e2)),
							A3($author$project$Views$diffDlRow, 'License', meta.dn + (' → ' + meta.e0), meta.dI),
							A3($author$project$Views$diffDlRow, 'Size delta', sizeArrow, !(!meta.eK))
						])),
					$author$project$Views$diffSubhead('Dependencies'),
					(!depChanges) ? A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-none')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('no dependency changes')
						])) : A2(
					$elm$html$Html$ul,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-fn-list')
						]),
					_Utils_ap(
						A2(
							$elm$core$List$map,
							function (dep) {
								return A2(
									$elm$html$Html$li,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('mono')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('+ ' + (dep.bs + (' ' + dep.b1)))
										]));
							},
							deps.ca),
						_Utils_ap(
							A2(
								$elm$core$List$map,
								function (dep) {
									return A2(
										$elm$html$Html$li,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('mono')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('- ' + dep.bs)
											]));
								},
								deps.er),
							A2(
								$elm$core$List$map,
								function (c) {
									return A2(
										$elm$html$Html$li,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('mono')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('~ ' + (c.bs + (': ' + (c.dq + (' → ' + c.e3)))))
											]));
								},
								deps.cz))))
				]));
	});
var $author$project$Views$diffDocView = F3(
	function (copiedCmd, doc, diffCmd) {
		var verdict = doc.ft ? A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-verdict vd-verdict-safe')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text('✓ Upgrade Safe')
				])) : A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-verdict vd-verdict-risk')
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(
					'⚠ Upgrade Has Risks' + ($elm$core$List$isEmpty(doc.ey) ? '' : (': ' + A2($elm$core$String$join, ' · ', doc.ey))))
				]));
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-body')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-verdict-row')
						]),
					_List_fromArray(
						[
							verdict,
							A2($author$project$Views$copySnippet, copiedCmd, diffCmd)
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-grid')
						]),
					_List_fromArray(
						[
							$author$project$Views$diffCapabilitiesColumn(doc.cu),
							$author$project$Views$diffContractsColumn(doc.cH),
							A2($author$project$Views$diffMetaDepsColumn, doc.cX, doc.dN)
						]))
				]));
	});
var $author$project$Views$diffResultBody = F3(
	function (copiedCmd, state, diffCmd) {
		switch (state.$) {
			case 0:
				return A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-hint')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Pick two versions and hit Compare — or click a row\'s diff link — to see capability, contract, dependency and metadata changes.')
						]));
			case 1:
				var fromV = state.a;
				var toV = state.b;
				return A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-hint vd-hint-loading')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Comparing ' + (fromV + (' → ' + (toV + '…'))))
						]));
			case 3:
				var err = state.a;
				return A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-error')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(err)
						]));
			default:
				var doc = state.a;
				return A3($author$project$Views$diffDocView, copiedCmd, doc, diffCmd);
		}
	});
var $elm$html$Html$option = _VirtualDom_node('option');
var $author$project$Views$seedDetailDiffHash = F3(
	function (name, fromV, toV) {
		return '/seeds/' + (name + ('?tab=versions&from=' + (fromV + ('&to=' + toV))));
	});
var $elm$html$Html$select = _VirtualDom_node('select');
var $elm$html$Html$Attributes$selected = $elm$html$Html$Attributes$boolProperty('selected');
var $author$project$Views$diffPanel = F6(
	function (copiedCmd, fromSel, toSel, state, d, versionsList) {
		var versionOptions = function (selectedVal) {
			return A2(
				$elm$core$List$map,
				function (v) {
					return A2(
						$elm$html$Html$option,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$value(v.b0),
								$elm$html$Html$Attributes$selected(
								_Utils_eq(v.b0, selectedVal))
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(v.b0)
							]));
				},
				versionsList);
		};
		var jsonHref = A3($author$project$Views$diffJsonHref, d.bs, fromSel, toSel);
		var diffCmd = A3($author$project$Views$diffCliCommand, d.bs, fromSel, toSel);
		var controls = A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-controls')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$label,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-field')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('vd-field-label')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('From')
								])),
							A2(
							$elm$html$Html$select,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('vd-select'),
									$elm$html$Html$Events$onInput($author$project$Types$DiffFromChanged)
								]),
							versionOptions(fromSel))
						])),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-arrow')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('→')
						])),
					A2(
					$elm$html$Html$label,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-field')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$span,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('vd-field-label')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('To')
								])),
							A2(
							$elm$html$Html$select,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('vd-select'),
									$elm$html$Html$Events$onInput($author$project$Types$DiffToChanged)
								]),
							versionOptions(toSel))
						])),
					A2(
					$elm$html$Html$button,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-compare-btn'),
							$elm$html$Html$Attributes$type_('button'),
							$elm$html$Html$Events$onClick(
							A3($author$project$Types$RunVersionDiff, d.bs, fromSel, toSel))
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Compare')
						])),
					function () {
					var fullDiffUrl = 'https://maraca.dev/#' + A3($author$project$Views$seedDetailDiffHash, d.bs, fromSel, toSel);
					var isCopied = _Utils_eq(
						copiedCmd,
						$elm$core$Maybe$Just(fullDiffUrl));
					return A2(
						$elm$html$Html$button,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class(
								'vd-copy-link-btn' + (isCopied ? ' vd-copy-link-copied' : '')),
								$elm$html$Html$Attributes$type_('button'),
								$elm$html$Html$Attributes$title('Copy deep link to this diff'),
								$elm$html$Html$Events$onClick(
								$author$project$Types$CopyInstall(fullDiffUrl))
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								isCopied ? 'Copied!' : 'Copy Link')
							]));
				}(),
					A2(
					$elm$html$Html$a,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$href(jsonHref),
							$elm$html$Html$Attributes$target('_blank'),
							$elm$html$Html$Attributes$rel('noopener'),
							$elm$html$Html$Attributes$class('vd-json-link'),
							$elm$html$Html$Attributes$title('Open raw JSON response')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('JSON ↗')
						]))
				]));
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('vd-card')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('vd-card-header')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$h3,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('vd-card-title')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text('Compare Versions (Contract & Capability Diff)')
								])),
							controls
						])),
					A3($author$project$Views$diffResultBody, copiedCmd, state, diffCmd)
				]));
	});
var $author$project$Views$shortHash = function (h) {
	return ($elm$core$String$length(h) > 16) ? (A2($elm$core$String$left, 16, h) + '…') : h;
};
var $author$project$Views$versionsPanel = F2(
	function (model, d) {
		var versionsList = $elm$core$List$reverse(d.b2);
		var canDiff = $elm$core$List$length(versionsList) >= 2;
		var diffCard = canDiff ? A6($author$project$Views$diffPanel, model.a2, model.t, model.u, model.C, d, versionsList) : $elm$html$Html$text('');
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$h2,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('panel-h2')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Published Versions')
						])),
					diffCard,
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('table-wrap')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$table,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('data-table')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$thead,
									_List_Nil,
									_List_fromArray(
										[
											A2(
											$elm$html$Html$tr,
											_List_Nil,
											_List_fromArray(
												[
													A2(
													$elm$html$Html$th,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text('Version')
														])),
													A2(
													$elm$html$Html$th,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text('Published')
														])),
													A2(
													$elm$html$Html$th,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text('Size')
														])),
													A2(
													$elm$html$Html$th,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text('Proof Status')
														])),
													A2(
													$elm$html$Html$th,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text('SHA-256')
														]))
												]))
										])),
									A2(
									$elm$html$Html$tbody,
									_List_Nil,
									A2(
										$elm$core$List$indexedMap,
										F2(
											function (idx, v) {
												var prevVersion = $elm$core$List$head(
													A2($elm$core$List$drop, idx + 1, versionsList));
												return A2(
													$elm$html$Html$tr,
													_List_Nil,
													_List_fromArray(
														[
															A2(
															$elm$html$Html$td,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('mono')
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(v.b0),
																	function () {
																	if (!prevVersion.$) {
																		var prev = prevVersion.a;
																		return A2(
																			$elm$html$Html$span,
																			_List_fromArray(
																				[
																					$elm$html$Html$Attributes$class('version-diff-link')
																				]),
																			_List_fromArray(
																				[
																					$elm$html$Html$text(' '),
																					A2(
																					$elm$html$Html$button,
																					_List_fromArray(
																						[
																							$elm$html$Html$Attributes$class('vd-row-diff-btn'),
																							$elm$html$Html$Attributes$type_('button'),
																							$elm$html$Html$Attributes$title('Compare ' + (prev.b0 + (' → ' + v.b0))),
																							$elm$html$Html$Events$onClick(
																							A3($author$project$Types$RunVersionDiff, d.bs, prev.b0, v.b0))
																						]),
																					_List_fromArray(
																						[
																							$elm$html$Html$text('diff')
																						]))
																				]));
																	} else {
																		return $elm$html$Html$text('');
																	}
																}()
																])),
															A2(
															$elm$html$Html$td,
															_List_Nil,
															_List_fromArray(
																[
																	$elm$html$Html$text(
																	$author$project$Views$shortTimestamp(v.aM))
																])),
															A2(
															$elm$html$Html$td,
															_List_Nil,
															_List_fromArray(
																[
																	$elm$html$Html$text(
																	$author$project$Views$formatBytes(v.bM))
																])),
															A2(
															$elm$html$Html$td,
															_List_Nil,
															_List_fromArray(
																[
																	$author$project$Views$proofInline(v.b_)
																])),
															A2(
															$elm$html$Html$td,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('mono muted-cell'),
																	$elm$html$Html$Attributes$title(v.e_)
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(
																	$author$project$Views$shortHash(v.e_))
																]))
														]));
											}),
										versionsList))
								]))
						]))
				]));
	});
var $author$project$Views$detailView = F2(
	function (model, d) {
		var latest = $elm$core$List$head(
			$elm$core$List$reverse(d.b2));
		var isRoot = d.ax === 'root';
		var depsCount = A2(
			$elm$core$Maybe$withDefault,
			0,
			A2(
				$elm$core$Maybe$map,
				function (v) {
					return $elm$core$List$length(v.cW);
				},
				latest));
		var cmd = A2($author$project$Views$installCmdFor, d.ax, d.bs);
		return A2(
			$elm$html$Html$div,
			_List_Nil,
			_List_fromArray(
				[
					A2(
					$elm$html$Html$section,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('pkg-banner')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('pkg-banner-inner')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('pkg-banner-left')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('breadcrumb')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$href('/'),
															$elm$html$Html$Events$onClick(
															$author$project$Types$NavigateTo($author$project$Types$Home))
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('maraca.dev')
														])),
													A2(
													$elm$html$Html$span,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text(' / ')
														])),
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$href(
															isRoot ? '#/roots' : ((d.ax === 'bin') ? '#/programs' : '#/seeds')),
															$elm$html$Html$Events$onClick(
															$author$project$Types$NavigateTo(
																isRoot ? $author$project$Types$Roots : ((d.ax === 'bin') ? $author$project$Types$Programs : $author$project$Types$SeedsList)))
														]),
													_List_fromArray(
														[
															$elm$html$Html$text(
															isRoot ? 'AnTT Roots' : ((d.ax === 'bin') ? 'Programs' : 'Seeds'))
														])),
													A2(
													$elm$html$Html$span,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text(' / ' + d.bs)
														]))
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('pkg-banner-title-row')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$h1,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('pkg-banner-name')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text(d.bs)
														])),
													A2(
													$elm$html$Html$span,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('pkg-banner-ver')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text(d.bo)
														])),
													$author$project$Views$kindPill(d.ax),
													function () {
													if ($elm$core$List$length(d.b2) >= 2) {
														var versionsNewest = $elm$core$List$reverse(d.b2);
														var prevV = $elm$core$List$head(
															A2($elm$core$List$drop, 1, versionsNewest));
														var latestV = $elm$core$List$head(versionsNewest);
														var diffLabel = function () {
															var _v1 = _Utils_Tuple2(prevV, latestV);
															if ((!_v1.a.$) && (!_v1.b.$)) {
																var p = _v1.a.a;
																var l = _v1.b.a;
																return 'Diff v' + (p.b0 + (' → v' + l.b0));
															} else {
																return '';
															}
														}();
														return A2(
															$elm$html$Html$button,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('banner-diff-btn'),
																	$elm$html$Html$Attributes$type_('button'),
																	$elm$html$Html$Attributes$title('Compare the two most recent versions'),
																	$elm$html$Html$Events$onClick(
																	function () {
																		var _v0 = _Utils_Tuple2(prevV, latestV);
																		if ((!_v0.a.$) && (!_v0.b.$)) {
																			var p = _v0.a.a;
																			var l = _v0.b.a;
																			return A3($author$project$Types$RunVersionDiff, d.bs, p.b0, l.b0);
																		} else {
																			return $author$project$Types$NoOp;
																		}
																	}())
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(diffLabel)
																]));
													} else {
														return $elm$html$Html$text('');
													}
												}(),
													function () {
													if (!latest.$) {
														var lv = latest.a;
														var closureSuffix = (d.cC.b$ && ($elm$core$List$length(d.cC.cA) > 1)) ? (' · ' + ($elm$core$String$fromInt(
															$elm$core$List$length(d.cC.cA)) + ' pkgs')) : '';
														var axSuffix = (!d.cC.bW) ? '' : (' · ' + ($elm$core$String$fromInt(d.cC.bW) + ' axioms'));
														var _v3 = A3($author$project$Views$bannerTierMeta, lv.b_.ay, lv.b_.V, lv.b_.ag);
														var bCls = _v3.a;
														var bLabel = _v3.b;
														return A2(
															$elm$html$Html$span,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class(bCls)
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(
																	_Utils_ap(
																		bLabel,
																		_Utils_ap(closureSuffix, axSuffix)))
																]));
													} else {
														return A2(
															$elm$html$Html$span,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('banner-proof-badge banner-proof-warn')
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('No Versions')
																]));
													}
												}(),
													function () {
													var _v4 = d.W;
													if (!_v4.$) {
														var sc = _v4.a;
														return A2(
															$elm$html$Html$span,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class(
																	'score-pill ' + $author$project$Views$scoreGradeClass(sc.aI)),
																	$elm$html$Html$Attributes$title(
																	'Deterministic verification-first quality score: ' + ($author$project$Views$formatScoreTenths(sc.X) + ('/100 (' + (sc.aI + ')'))))
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(
																	'Score ' + (sc.aI + (' · ' + ($author$project$Views$formatScoreTenths(sc.X) + '/100'))))
																]));
													} else {
														return $elm$html$Html$text('');
													}
												}()
												])),
											A2(
											$elm$html$Html$p,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('pkg-banner-desc')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(d.aw)
												]))
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('pkg-banner-right')
										]),
									_List_fromArray(
										[
											A2($author$project$Views$copySnippet, model.a2, cmd)
										]))
								]))
						])),
					A2($author$project$Views$mirrorClaimBanner, model, d),
					$author$project$Views$advisoryBanner(model.ah),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('tabs-bar')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('tabs-inner')
								]),
							_List_fromArray(
								[
									A3($author$project$Views$tabBtn, model.F, 0, 'Readme'),
									A3($author$project$Views$tabBtn, model.F, 1, 'Proofs & Verification'),
									A3(
									$author$project$Views$tabBtn,
									model.F,
									2,
									'Benchmarks (' + ($elm$core$String$fromInt(
										$elm$core$List$length(model.ai)) + ')')),
									A3(
									$author$project$Views$tabBtn,
									model.F,
									3,
									'Dependencies (' + ($elm$core$String$fromInt(depsCount) + ')')),
									A3(
									$author$project$Views$tabBtn,
									model.F,
									4,
									'Versions (' + ($elm$core$String$fromInt(
										$elm$core$List$length(d.b2)) + ')'))
								]))
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('container detail-body')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('detail-main')
								]),
							_List_fromArray(
								[
									function () {
									var _v5 = model.F;
									switch (_v5) {
										case 0:
											return A2(
												$elm$html$Html$div,
												_List_Nil,
												_List_fromArray(
													[
														function () {
														if (!latest.$) {
															var v = latest.a;
															return A3($author$project$Views$compactCertStrip, isRoot, d.cC, v);
														} else {
															return $elm$html$Html$text('');
														}
													}(),
														function () {
														var _v7 = model.aj;
														if (!_v7.$) {
															var iface = _v7.a;
															return _Utils_eq(iface.bs, d.bs) ? $author$project$Views$provenSummaryCard(iface) : $elm$html$Html$text('');
														} else {
															return $elm$html$Html$text('');
														}
													}(),
														function () {
														var _v8 = model.ai;
														if (_v8.b) {
															var firstRun = _v8.a;
															return $author$project$Views$benchHighlightStrip(firstRun);
														} else {
															return $elm$html$Html$text('');
														}
													}(),
														$elm$core$String$isEmpty(
														$elm$core$String$trim(d.ej)) ? $elm$html$Html$text('') : A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('panel readme-panel')
															]),
														_List_fromArray(
															[
																A2(
																$elm$html$Html$div,
																_List_fromArray(
																	[
																		$elm$html$Html$Attributes$class('readme-body')
																	]),
																$author$project$Views$renderMarkdown(d.ej))
															]))
													]));
										case 1:
											if (!latest.$) {
												var v = latest.a;
												return A4($author$project$Views$fullCertificatePanel, isRoot, d.cC, v, model.aj);
											} else {
												return A2(
													$elm$html$Html$div,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('state-box')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('No verification certificate available.')
														]));
											}
										case 2:
											return A3($author$project$Views$benchmarksPanel, model.a2, d, model.ai);
										case 3:
											return A2($author$project$Views$dependenciesPanel, d, latest);
										default:
											return A2($author$project$Views$versionsPanel, model, d);
									}
								}()
								])),
							A2(
							$elm$html$Html$aside,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('detail-sidebar')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('side-card')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Install')
												])),
											(d.ax === 'bin') ? A2(
											$elm$html$Html$div,
											_List_Nil,
											_List_fromArray(
												[
													A2(
													$elm$html$Html$p,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('side-note')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Install this Rattle executable globally to ~/.local/bin:')
														])),
													A2($author$project$Views$copySnippet, model.a2, cmd)
												])) : A2(
											$elm$html$Html$div,
											_List_Nil,
											_List_fromArray(
												[
													A2(
													$elm$html$Html$p,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('side-note')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Run the following maraca command in your project directory:')
														])),
													A2($author$project$Views$copySnippet, model.a2, cmd),
													A2(
													$elm$html$Html$p,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('side-note')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Or add the following line to your maraca.toml:')
														])),
													A2(
													$elm$html$Html$pre,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('toml-box')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text(d.bs + (' = \"' + (d.bo + '\"')))
														])),
													A2(
													$elm$html$Html$p,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('side-note')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Or via cargo-rattle (live RFC 0000 index):')
														])),
													A2($author$project$Views$copySnippet, model.a2, 'cargo-rattle add ' + (d.bs + ' --index https://maraca.dev/rattle-index/')),
													A2(
													$elm$html$Html$p,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('side-note')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Or via Bazel Bzlmod (live BCR — add common --registry=https://maraca.dev/bcr to .bazelrc):')
														])),
													A2($author$project$Views$copySnippet, model.a2, 'bazel_dep(name = \"' + (d.bs + ('\", version = \"' + (d.bo + '\")')))),
													A2(
													$elm$html$Html$p,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('side-note'),
															A2($elm$html$Html$Attributes$style, 'margin-top', '0.6rem')
														]),
													_List_fromArray(
														[
															A2(
															$elm$html$Html$a,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('side-builder-link'),
																	$elm$html$Html$Attributes$href(
																	$author$project$Views$builderShareHash(
																		_List_fromArray(
																			[d.bs]))),
																	$elm$html$Html$Events$onClick(
																	$author$project$Types$NavigateTo(
																		$author$project$Types$BuilderRoute(
																			_List_fromArray(
																				[d.bs]))))
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('+ Open in Stack Builder ↗')
																]))
														]))
												]))
										])),
									function () {
									var _v10 = d.W;
									if (!_v10.$) {
										var sc = _v10.a;
										return $author$project$Views$scoreBreakdownSideCard(sc);
									} else {
										var _v11 = model.ak;
										if (!_v11.$) {
											var sc = _v11.a;
											return _Utils_eq(sc.aO, d.bs) ? $author$project$Views$scoreBreakdownSideCard(sc) : $elm$html$Html$text('');
										} else {
											return $elm$html$Html$text('');
										}
									}
								}(),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('side-card')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('README Badges')
												])),
											A2(
											$elm$html$Html$p,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-note')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Embed live proof, quality score, download, and Couplet badges in your README:')
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('badge-preview'),
													A2($elm$html$Html$Attributes$style, 'display', 'flex'),
													A2($elm$html$Html$Attributes$style, 'flex-wrap', 'wrap'),
													A2($elm$html$Html$Attributes$style, 'gap', '6px')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$img,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$src('/badge/' + (d.bs + '.svg')),
															$elm$html$Html$Attributes$alt('maraca.dev proof tier for ' + d.bs)
														]),
													_List_Nil),
													A2(
													$elm$html$Html$img,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$src('/badge/' + (d.bs + '.svg?metric=score')),
															$elm$html$Html$Attributes$alt('maraca.dev quality score for ' + d.bs)
														]),
													_List_Nil),
													A2(
													$elm$html$Html$img,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$src('/badge/' + (d.bs + '.svg?metric=downloads')),
															$elm$html$Html$Attributes$alt('maraca.dev downloads for ' + d.bs)
														]),
													_List_Nil),
													A2(
													$elm$html$Html$img,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$src('/badge/' + (d.bs + '.svg?metric=couplet')),
															$elm$html$Html$Attributes$alt('Couplet uniqueness for ' + d.bs)
														]),
													_List_Nil),
													A2(
													$elm$html$Html$img,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$src('/badge/' + (d.bs + '.svg?metric=capabilities')),
															$elm$html$Html$Attributes$alt('Capabilities badge')
														]),
													_List_Nil)
												])),
											A2($author$project$Views$copySnippet, model.a2, '[![maraca proof](https://maraca.dev/badge/' + (d.bs + ('.svg)](https://maraca.dev/seeds/' + (d.bs + (') [![maraca score](https://maraca.dev/badge/' + (d.bs + ('.svg?metric=score)](https://maraca.dev/seeds/' + (d.bs + (') [![maraca downloads](https://maraca.dev/badge/' + (d.bs + ('.svg?metric=downloads)](https://maraca.dev/seeds/' + (d.bs + ')')))))))))))),
											A2(
											$elm$html$Html$p,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-note')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Or add a Built with maraca badge:')
												])),
											A2($author$project$Views$copySnippet, model.a2, '[![Built with maraca](https://img.shields.io/badge/built%20with-maraca-f5b82e)](https://github.com/apenugon/maraca)')
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('side-card')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Metadata')
												])),
											A2(
											$elm$html$Html$dl,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('meta-dl')
												]),
											_List_fromArray(
												[
													A2($author$project$Views$metaRow, 'Version', d.bo),
													A2($author$project$Views$metaRow, 'Owner', '@' + d.bv),
													A2(
													$author$project$Views$metaRow,
													'Kind',
													isRoot ? 'AnTT Root (proof library)' : ('Rattle Seed (' + (d.ax + ')'))),
													A2($author$project$Views$metaRow, 'License', d.bq),
													A2(
													$author$project$Views$metaRow,
													'Downloads',
													$author$project$Views$formatCount(d.Q)),
													function () {
													if (!latest.$) {
														var v = latest.a;
														return A2(
															$author$project$Views$metaRow,
															'Archive Size',
															$author$project$Views$formatBytes(v.bM));
													} else {
														return $elm$html$Html$text('');
													}
												}(),
													function () {
													if (!latest.$) {
														var v = latest.a;
														return A2(
															$author$project$Views$metaRow,
															'Verified',
															$author$project$Views$shortTimestamp(v.b_.fz));
													} else {
														return $elm$html$Html$text('');
													}
												}()
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-actions')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('btn-primary-full'),
															$elm$html$Html$Attributes$href('/api/v1/seeds/' + (d.bs + ('/' + (d.bo + '/download')))),
															$elm$html$Html$Attributes$target('_blank')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Download ' + (d.bs + ('-' + (d.bo + '.tar.gz'))))
														])),
													$elm$core$String$isEmpty(d.aN) ? $elm$html$Html$text('') : A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('btn-secondary-full'),
															$elm$html$Html$Attributes$href(d.aN),
															$elm$html$Html$Attributes$target('_blank')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Repository ↗')
														])),
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('btn-secondary-full'),
															$elm$html$Html$Attributes$href('/api/v1/seeds/' + (d.bs + ('/versions/' + (d.bo + '/contracts')))),
															$elm$html$Html$Attributes$target('_blank'),
															$elm$html$Html$Attributes$title('Machine-readable Contracts Document (maraca-contracts-v1) for ' + (d.bs + (' v' + d.bo)))
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Contracts JSON')
														])),
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('btn-secondary-full'),
															$elm$html$Html$Attributes$href('/api/v1/seeds/' + (d.bs + ('/versions/' + (d.bo + '/capabilities')))),
															$elm$html$Html$Attributes$target('_blank'),
															$elm$html$Html$Attributes$title('Machine-readable Capabilities Document (maraca-capabilities-v1) for ' + (d.bs + (' v' + d.bo)))
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Capabilities JSON')
														])),
													($elm$core$List$length(d.b2) >= 2) ? A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('btn-secondary-full'),
															$elm$html$Html$Attributes$href('/api/v1/seeds/' + (d.bs + '/diff')),
															$elm$html$Html$Attributes$target('_blank'),
															$elm$html$Html$Attributes$rel('noopener'),
															$elm$html$Html$Attributes$title('Machine-readable version diff for ' + (d.bs + ' (all versions)'))
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Diff JSON')
														])) : $elm$html$Html$text(''),
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('btn-secondary-full'),
															$elm$html$Html$Attributes$href('/api/v1/seeds/' + (d.bs + '/interface')),
															$elm$html$Html$Attributes$target('_blank')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Formal Interface JSON')
														]))
												]))
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('side-card')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(
													'Used By (' + ($elm$core$String$fromInt(
														$elm$core$List$length(d.ev)) + ')'))
												])),
											$elm$core$List$isEmpty(d.ev) ? A2(
											$elm$html$Html$p,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-note')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('No published dependents yet.')
												])) : A2(
											$elm$html$Html$ul,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('side-dep-list')
												]),
											A2(
												$elm$core$List$map,
												function (n) {
													return A2(
														$elm$html$Html$li,
														_List_Nil,
														_List_fromArray(
															[
																A2(
																$elm$html$Html$a,
																_List_fromArray(
																	[
																		$elm$html$Html$Attributes$class('side-dep-link'),
																		$elm$html$Html$Attributes$href(
																		$author$project$Views$routeToHash(
																			$author$project$Types$SeedDetail(n))),
																		$elm$html$Html$Events$onClick(
																		$author$project$Types$NavigateTo(
																			$author$project$Types$SeedDetail(n)))
																	]),
																_List_fromArray(
																	[
																		$elm$html$Html$text(n)
																	]))
															]));
												},
												d.ev))
										]))
								]))
						]))
				]));
	});
var $author$project$Types$ByName = 3;
var $author$project$Types$BySpeed = 2;
var $author$project$Types$ByUpdated = 4;
var $author$project$Types$KeywordChanged = function (a) {
	return {$: 17, a: a};
};
var $author$project$Types$ToggleVerifiedOnly = {$: 15};
var $author$project$Types$ToggleZeroAxiomsOnly = {$: 16};
var $author$project$Views$speedPillSummary = function (s) {
	var _v0 = s.a0;
	if (!_v0.$) {
		var sx = _v0.a;
		var cls = (sx >= 1.0) ? 'proof-inline proof-ok' : 'proof-inline proof-warn';
		var baseSuffix = function () {
			var _v1 = s.a_;
			if (!_v1.$) {
				var b = _v1.a;
				return $elm$core$String$isEmpty(b) ? '' : (' vs ' + b);
			} else {
				return '';
			}
		}();
		return A2(
			$elm$html$Html$span,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(cls),
					$elm$html$Html$Attributes$title(
					'Hardware-tagged head-to-head benchmark: ' + ($author$project$Views$format2(sx) + ('×' + baseSuffix)))
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(
					'⚡ ' + ($author$project$Views$format2(sx) + ('×' + baseSuffix)))
				]));
	} else {
		return $elm$html$Html$text('');
	}
};
var $author$project$Views$fullListRow = F2(
	function (copiedCmd, s) {
		var cmd = A2($author$project$Views$installCmdFor, s.ax, s.bs);
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('list-row')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('list-row-left')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('list-row-title')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$a,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('pkg-name-lg'),
											$elm$html$Html$Attributes$href(
											$author$project$Views$routeToHash(
												$author$project$Types$SeedDetail(s.bs))),
											$elm$html$Html$Events$onClick(
											$author$project$Types$NavigateTo(
												$author$project$Types$SeedDetail(s.bs)))
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(s.bs)
										])),
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('pkg-ver')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('v' + s.bo)
										])),
									$author$project$Views$kindPill(s.ax),
									$author$project$Views$proofInlineSummary(s),
									A3($author$project$Views$scorePillSummary, s.W, s.X, s.aI),
									$author$project$Views$speedPillSummary(s)
								])),
							A2(
							$elm$html$Html$p,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('list-row-desc')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(s.aw)
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('list-row-meta')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('meta-item')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(s.bq)
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('kw-inline-list')
										]),
									A2(
										$elm$core$List$map,
										function (k) {
											return A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('kw-pill')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('#' + k)
													]));
										},
										s.bm))
								]))
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('list-row-right')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('row-stats-stack')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('row-metric')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$strong,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(
													(s.ax === 'root') ? $author$project$Views$formatCount(s.bT) : $elm$core$String$fromInt(s.bT))
												])),
											A2(
											$elm$html$Html$span,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(
													(s.ax === 'root') ? ' declarations' : ' tests')
												]))
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('row-metric')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$strong,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(
													$author$project$Views$formatCount(s.Q))
												])),
											A2(
											$elm$html$Html$span,
											_List_Nil,
											_List_fromArray(
												[
													$elm$html$Html$text(' downloads')
												]))
										]))
								])),
							A2(
							$elm$html$Html$button,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('row-copy-btn'),
									$elm$html$Html$Attributes$type_('button'),
									$elm$html$Html$Events$onClick(
									$author$project$Types$CopyInstall(cmd)),
									$elm$html$Html$Attributes$title('Copy `' + (cmd + '`'))
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(
									_Utils_eq(
										copiedCmd,
										$elm$core$Maybe$Just(cmd)) ? 'Copied ✓' : 'Copy install')
								]))
						]))
				]));
	});
var $author$project$Types$SortChanged = function (a) {
	return {$: 19, a: a};
};
var $author$project$Views$sortFromString = function (v) {
	switch (v) {
		case 'score':
			return $author$project$Types$SortChanged(1);
		case 'speed':
			return $author$project$Types$SortChanged(2);
		case 'name':
			return $author$project$Types$SortChanged(3);
		case 'updated':
			return $author$project$Types$SortChanged(4);
		default:
			return $author$project$Types$SortChanged(0);
	}
};
var $author$project$Views$directoryView = F2(
	function (mode, model) {
		var unitLabel = function () {
			switch (mode) {
				case 2:
					return ' roots';
				case 1:
					return ' programs';
				default:
					return ' seeds';
			}
		}();
		var sub = function () {
			switch (mode) {
				case 2:
					return 'Pure .antt proof libraries checked directly by AnTT. Roots grow from seeds.';
				case 1:
					return 'Runnable Rattle programs compiled & verified locally from source via `maraca install <name>`.';
				default:
					return 'Proof-carrying Rattle libraries with machine-checked contracts, ready to add with `maraca add <name>`.';
			}
		}();
		var keywords = function () {
			switch (mode) {
				case 2:
					return _List_fromArray(
						['mathlib', 'cubical', 'reals', 'algebra', 'solver', 'seplogic', 'rattle', 'semantics', 'floats']);
				case 1:
					return _List_fromArray(
						['cli', 'security', 'compression', 'solver', 'video', 'audit', 'seccomp']);
				default:
					return _List_fromArray(
						['finance', 'crypto', 'kernel', 'parser', 'compression', 'http', 'json', 'verified']);
			}
		}();
		var heading = function () {
			switch (mode) {
				case 2:
					return 'AnTT Roots — Pure Proof & Mathlib Libraries';
				case 1:
					return 'Rattle Programs';
				default:
					return 'Verified Rattle Seeds';
			}
		}();
		var filtered = model.aV ? A2(
			$elm$core$List$filter,
			function (s) {
				return !s.bW;
			},
			model.az) : model.az;
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('container dir-page')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('dir-header')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_Nil,
							_List_fromArray(
								[
									A2(
									$elm$html$Html$h1,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('dir-title')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(heading)
										])),
									A2(
									$elm$html$Html$p,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('dir-sub')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(sub)
										]))
								]))
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('dir-layout')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$aside,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('dir-sidebar')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('filter-box')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('filter-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Package Type')
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('filter-links')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class(
															'filter-link' + ((!mode) ? ' filter-link-active' : '')),
															$elm$html$Html$Attributes$href('/seeds'),
															$elm$html$Html$Events$onClick(
															$author$project$Types$NavigateTo($author$project$Types$SeedsList))
														]),
													_List_fromArray(
														[
															A2(
															$elm$html$Html$span,
															_List_Nil,
															_List_fromArray(
																[
																	$elm$html$Html$text('Rattle Seeds')
																])),
															A2(
															$elm$html$Html$span,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('filter-count')
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(
																	$elm$core$String$fromInt(model.bi.e9))
																]))
														])),
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class(
															'filter-link' + ((mode === 1) ? ' filter-link-active' : '')),
															$elm$html$Html$Attributes$href('/programs'),
															$elm$html$Html$Events$onClick(
															$author$project$Types$NavigateTo($author$project$Types$Programs))
														]),
													_List_fromArray(
														[
															A2(
															$elm$html$Html$span,
															_List_Nil,
															_List_fromArray(
																[
																	$elm$html$Html$text('Programs')
																])),
															A2(
															$elm$html$Html$span,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('filter-count')
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(
																	$elm$core$String$fromInt(model.bi.fc))
																]))
														])),
													A2(
													$elm$html$Html$a,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class(
															'filter-link' + ((mode === 2) ? ' filter-link-active' : '')),
															$elm$html$Html$Attributes$href('/roots'),
															$elm$html$Html$Events$onClick(
															$author$project$Types$NavigateTo($author$project$Types$Roots))
														]),
													_List_fromArray(
														[
															A2(
															$elm$html$Html$span,
															_List_Nil,
															_List_fromArray(
																[
																	$elm$html$Html$text('AnTT Roots')
																])),
															A2(
															$elm$html$Html$span,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class('filter-count')
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text(
																	$elm$core$String$fromInt(model.bi.fe))
																]))
														]))
												]))
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('filter-box')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('filter-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Verification')
												])),
											A2(
											$elm$html$Html$label,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('check-row')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$input,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$type_('checkbox'),
															$elm$html$Html$Attributes$checked(model.h),
															$elm$html$Html$Events$onClick($author$project$Types$ToggleVerifiedOnly)
														]),
													_List_Nil),
													A2(
													$elm$html$Html$span,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text('Machine-checked only')
														]))
												])),
											A2(
											$elm$html$Html$label,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('check-row')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$input,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$type_('checkbox'),
															$elm$html$Html$Attributes$checked(model.aV),
															$elm$html$Html$Events$onClick($author$project$Types$ToggleZeroAxiomsOnly)
														]),
													_List_Nil),
													A2(
													$elm$html$Html$span,
													_List_Nil,
													_List_fromArray(
														[
															$elm$html$Html$text('Zero axioms only')
														]))
												]))
										])),
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('filter-box')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('filter-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text('Keywords')
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('filter-links')
												]),
											A2(
												$elm$core$List$cons,
												A2(
													$elm$html$Html$button,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class(
															'filter-link' + (_Utils_eq(model.o, $elm$core$Maybe$Nothing) ? ' filter-link-active' : '')),
															$elm$html$Html$Attributes$type_('button'),
															$elm$html$Html$Events$onClick(
															$author$project$Types$KeywordChanged($elm$core$Maybe$Nothing))
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('All topics')
														])),
												A2(
													$elm$core$List$map,
													function (kw) {
														return A2(
															$elm$html$Html$button,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$class(
																	'filter-link' + (_Utils_eq(
																		model.o,
																		$elm$core$Maybe$Just(kw)) ? ' filter-link-active' : '')),
																	$elm$html$Html$Attributes$type_('button'),
																	$elm$html$Html$Events$onClick(
																	$author$project$Types$KeywordChanged(
																		_Utils_eq(
																			model.o,
																			$elm$core$Maybe$Just(kw)) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(kw)))
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('#' + kw)
																]));
													},
													keywords)))
										]))
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('dir-results')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('results-bar')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$span,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('results-count')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(
													'Showing ' + ($elm$core$String$fromInt(
														$elm$core$List$length(filtered)) + (unitLabel + function () {
														var _v0 = model.o;
														if (!_v0.$) {
															var kw = _v0.a;
															return ' tagged #' + kw;
														} else {
															return '';
														}
													}())))
												])),
											A2(
											$elm$html$Html$div,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('sort-wrap')
												]),
											_List_fromArray(
												[
													A2(
													$elm$html$Html$span,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('sort-label')
														]),
													_List_fromArray(
														[
															$elm$html$Html$text('Sort by')
														])),
													A2(
													$elm$html$Html$select,
													_List_fromArray(
														[
															$elm$html$Html$Attributes$class('sort-select'),
															A2(
															$elm$html$Html$Events$on,
															'change',
															A2(
																$elm$json$Json$Decode$map,
																$author$project$Views$sortFromString,
																A2(
																	$elm$json$Json$Decode$at,
																	_List_fromArray(
																		['target', 'value']),
																	$elm$json$Json$Decode$string)))
														]),
													_List_fromArray(
														[
															A2(
															$elm$html$Html$option,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$value('downloads'),
																	$elm$html$Html$Attributes$selected(!model.r)
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('Most Downloaded')
																])),
															A2(
															$elm$html$Html$option,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$value('score'),
																	$elm$html$Html$Attributes$selected(model.r === 1)
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('Highest Quality Score')
																])),
															A2(
															$elm$html$Html$option,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$value('speed'),
																	$elm$html$Html$Attributes$selected(model.r === 2)
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('Fastest vs Rust/C')
																])),
															A2(
															$elm$html$Html$option,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$value('name'),
																	$elm$html$Html$Attributes$selected(model.r === 3)
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('Alphabetical')
																])),
															A2(
															$elm$html$Html$option,
															_List_fromArray(
																[
																	$elm$html$Html$Attributes$value('updated'),
																	$elm$html$Html$Attributes$selected(model.r === 4)
																]),
															_List_fromArray(
																[
																	$elm$html$Html$text('Recently Updated')
																]))
														]))
												]))
										])),
									$elm$core$List$isEmpty(filtered) ? A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('state-box')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('No matching packages found.')
										])) : A2(
									$elm$html$Html$div,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('results-list')
										]),
									A2(
										$elm$core$List$map,
										$author$project$Views$fullListRow(model.a2),
										filtered))
								]))
						]))
				]));
	});
var $author$project$Views$docStep = F5(
	function (copiedCmd, num, title, desc, cmd) {
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel doc-step')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('doc-num')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(num)
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('doc-step-body')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$h3,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('doc-step-title')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(title)
								])),
							A2(
							$elm$html$Html$p,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('doc-step-desc')
								]),
							$author$project$Views$renderInline(desc)),
							A2($author$project$Views$copySnippet, copiedCmd, cmd)
						]))
				]));
	});
var $elm$html$Html$Attributes$id = $elm$html$Html$Attributes$stringProperty('id');
var $author$project$Views$docsView = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container dir-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('dir-header')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h1,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-title')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Documentation & Reference')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-sub')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Why maraca, Seeds/Programs/Roots, proof-pinned maraca.lock, zero-trust [policy] auditing, maraca.toml, and zero-Bazel workflows.')
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Why maraca?')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel docs-trust-card')
							]),
						$author$project$Views$renderMarkdown('\nBuilding with Rattle should not require a 4-hour Bazel bootstrap or blind trust in unverified third-party packages. **maraca** is built specifically for formal-verification workflows — for both human engineers and AI coding swarms:\n\n| Pillar | What maraca provides |\n|---|---|\n| **Zero-Bazel native driver, zero runtime deps** | Static Linux x86-64 and native macOS Apple Silicon binaries drive `rattle` and `antt` directly (~2s incremental builds). No Bazel, Homebrew, Rust, Python, or external `zstd` needed. |\n| **Only formally verified build system (Bazel is not verified)** | Bazel is millions of lines of unverified Java/Starlark. **maraca** replaces Bazel completely and formally proves its build-system & package-manager core in Rattle + AnTT: `maraca_core` (18/18 `#[total]` public functions, 0 axioms, 0 holes) and whole-program-verified x86-64 ELF `maraca_planner` (`maraca install maraca_planner`), proving subcommand routing, zero-Bazel step ordering, stale-cache purging, workspace DAG waves, `[policy]` verdicts, lockfile drift gates, and contract-weakening diffs (leaving only OS child-process spawning outside Rattle 0.1.0\'s single-process syscall theorem). |\n| **Zero-trust server-side verification & honest spec grading** | Unlike tarball-only registries, `maraca.dev` never trusts client-submitted proofs. Every upload is recompiled, proved, and tested from source inside an offline sandbox with its entire transitive dependency closure (`✓ Verified Together`), statically audited for 0 axioms / 0 proof holes, and graded per-`pub fn` for **value-level spec compliance** vs. bounds-only contracts — backed locally by AnTT proof-level mutation testing (`maraca shake --mutate`). |\n| **Proof-pinned reproducible lockfile (`maraca.lock`)** | Pins exact versions, tarball/Git commit SHA-256 digests, proof certificates (`proved`, `axioms`, `proof_holes`), and Stage-5 compiler SHA-256. Enforce zero drift in CI via `maraca lock --check`, `--locked`, and offline `--frozen`. |\n| **Zero-trust `[policy]` (`used_functional` default)** | Call-site contract auditing lets you adopt partially verified crates (e.g. async runtimes) safely whenever every function **your crate calls** has machine-checked AnTT contracts — or tighten to `full_functional` / `strict` with per-crate allowlists and vacuous-contract rejection. |\n| **Proof-Checked SemVer & second-kernel recheck** | `maraca diff --fail-on-weakening` and `maraca update` block upgrades that weaken `ensures`, strengthen `requires`, or add `unsafe`/`extern`. `maraca shake --recheck-core` independently rechecks theorems via `antt-core`. |\n| **Workspaces, MCP & AI Agent Swarms** | `[workspace]` monorepos, `maraca plan --json` parallel swarm waves, `maraca impact` reverse-DAG change analysis, `maraca tree --io` capability auditing, `maraca lemmas` (21,969-decl AnTT theorem search), built-in 15-tool MCP stdio server (`maraca mcp`), hosted 13-tool remote MCP (`https://maraca.dev/mcp` incl. `get_contracts`, `get_capabilities`, `diff_versions`), `maraca doctor`, `maraca inspect`, `maraca shake --brief`, `/llms.txt`, `/skill.md`, Stack Builder (`/#/builder`), and `apenugon/maraca@main` GitHub Action. |\n| **Sandboxed `Verified Together ✓` Registry + BYO Compiler** | Every upload to `maraca.dev` is re-proved in an isolated sandbox with its transitive closure and tagged with hardware benchmarks — or point `MARACA_RATTLE_DIR` at your own locally bootstrapped `anthropics/rattle` checkout for full trust independence. |\n'))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Three Kinds of Packages')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-lead')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('In maraca, '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('roots grow from seeds')
									])),
								$elm$html$Html$text('. Reusable Rattle libraries are '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('Seeds')
									])),
								$elm$html$Html$text(', installable executables are '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('Programs')
									])),
								$elm$html$Html$text(', and pure mathematical theories and proof libraries are '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('AnTT Roots')
									])),
								$elm$html$Html$text('. All three are configured with '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('maraca.toml')
									])),
								$elm$html$Html$text(' (legacy '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('Seed.toml')
									])),
								$elm$html$Html$text(' remains fully supported).')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-compare-grid')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel docs-concept-card')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('kind-pill kind-lib')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('seed')
													])),
												A2(
												$elm$html$Html$h3,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Rattle Seeds (Libraries)')
													]))
											])),
										A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-body')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Reusable proof-carrying Rattle libraries ('),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('kind = \"lib\"')
													])),
												$elm$html$Html$text('). Pure functions carry formal '),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('requires')
													])),
												$elm$html$Html$text(' / '),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('ensures')
													])),
												$elm$html$Html$text(' contracts checked by AnTT down to x86-64 Linux machine code.')
											])),
										A2(
										$elm$html$Html$ul,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-list')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Layout: ')
															])),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca.toml')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('src/lib.rt')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('specs/*.antt')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('proofs/*.antt')
															]))
													])),
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Usage: ')
															])),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca add fin_money')
															])),
														$elm$html$Html$text(' then '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('use fin_money::Money;')
															]))
													])),
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Examples: ')
															])),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/fin_money'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('fin_money')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('fin_money')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/sha256'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('sha256')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('sha256')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/rattle_async'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('rattle_async')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('rattle_async')
															]))
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel docs-concept-card')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('kind-pill kind-bin')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('program')
													])),
												A2(
												$elm$html$Html$h3,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Rattle Programs (Binaries)')
													]))
											])),
										A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-body')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Runnable CLI applications and tools ('),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('kind = \"bin\"')
													])),
												$elm$html$Html$text(') built from verified source directly into '),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('~/.local/bin')
													])),
												$elm$html$Html$text(' via '),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('maraca install')
													])),
												$elm$html$Html$text(' — no precompiled third-party binaries.')
											])),
										A2(
										$elm$html$Html$ul,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-list')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Layout: ')
															])),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca.toml')
															])),
														$elm$html$Html$text(' ('),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('kind = \"bin\"')
															])),
														$elm$html$Html$text('), '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('src/main.rt')
															])),
														$elm$html$Html$text(', optional '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('bin_name')
															]))
													])),
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Usage: ')
															])),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca install rattle_frost')
															])),
														$elm$html$Html$text(' or '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca run')
															]))
													])),
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Examples: ')
															])),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/rattle_frost'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('rattle_frost')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('rattle_frost')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/rzip'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('rzip')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('rzip')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/andrewframes'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('andrewframes')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('andrewframes')
															]))
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel docs-concept-card')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('kind-pill kind-root')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('root')
													])),
												A2(
												$elm$html$Html$h3,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('AnTT Roots (Proof Libraries)')
													]))
											])),
										A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-body')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Pure formal mathematics and proof libraries written in AnTT ('),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('kind = \"root\"')
													])),
												$elm$html$Html$text(') — analogous to Lean\'s '),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('mathlib')
													])),
												$elm$html$Html$text('. Zero runtime code: only definitions, theorems, algebraic laws, and tactics.')
											])),
										A2(
										$elm$html$Html$ul,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('docs-concept-list')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Layout: ')
															])),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca.toml')
															])),
														$elm$html$Html$text(' ('),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('kind = \"root\"')
															])),
														$elm$html$Html$text('), '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('antt-project.json')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('src/*.antt')
															]))
													])),
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Usage: ')
															])),
														$elm$html$Html$text('Import theorems in specs/proofs via '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('ghost { from ... use ... };')
															]))
													])),
												A2(
												$elm$html$Html$li,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('Examples: ')
															])),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/antt_std'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('antt_std')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('antt_std')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/antt_mathlib'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('antt_mathlib')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('antt_mathlib')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$href('/seeds/rattle_contracts'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo(
																	$author$project$Types$SeedDetail('rattle_contracts')))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('rattle_contracts')
															]))
													]))
											]))
									]))
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Verification Tiers & What Is Actually Proved')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-lead')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Not all verified packages prove the same thing. Every package detail page on maraca.dev separates '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('what is mathematically proved by AnTT')
									])),
								$elm$html$Html$text(' from '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('what is only tested or trusted outside the kernel')
									])),
								$elm$html$Html$text('.')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel docs-trust-card')
							]),
						$author$project$Views$renderMarkdown('\n| Tier Badge | What It Guarantees | What Remains Outside the Proof |\n|---|---|---|\n| **★ Fully Spec-Verified** (`full_spec`) | **Highest bar:** 100% of `pub fn`s carry machine-checked, **value-level** AnTT specification contracts (exact spec equations, biconditionals, or full state transitions — not just lengths/bounds), 0 axioms, 0 holes, 0 vacuous clauses. | Whether the mathematical spec in `specs/*.antt` matches your product intent, hardware errata, and OS syscalls inside any `#[unconfined]` IO entrypoint. |\n| **◐ Partial (Bounds & Safety)** (`partial_spec`) | 100% of `pub fn`s carry non-vacuous AnTT contracts (`0` axioms, `0` holes) and prove memory/bounds/termination safety, **but** one or more functions only constrain lengths, ranges, empty-input guards, or one-sided `elim ... Err _ ↦ ⊤`. | Full input-output spec compliance on the flagged `bounds_only` functions (listed explicitly on every package page). Run `maraca shake --mutate` to test which contracts survive sabotage! |\n| **◐ Partial Functional Proofs** (`partial_functional`) | Some `pub fn`s carry AnTT `requires`/`ensures` contracts; the remaining public functions are proved memory-safe (and `#[total]` where marked) and tested. | Uncontracted functions are not functionally proved against a formal spec — use `used_functional` policy (default) to ensure every function **you** call is proved. |\n| **Total & Panic-Free / Memory Safe** | Every function is Rattle-proved free of undefined behavior, buffer overflows, data races, and integer overflow; `#[total]` functions are also proved to terminate and never panic. | End-to-end input/output semantics are checked by unit tests rather than AnTT functional theorems. |\n| **✓ Verified Together (N)** | The package **and** all N−1 transitive dependencies were independently re-verified server-side with 0 proof holes under the exact same Stage-5 compiler SHA-256. | Same trusted base as Rattle\'s threat model (compiler, AnTT kernel, Linux syscall model). |\n| **Compiled · Unproved** | Compiles cleanly from Rattle source inside the sandbox (`proved = false`). Clearly badged so unproved programs are never mistaken for verified ones. | No AnTT proof verdict; safety and correctness rely on tests and manual review. |\n\n### Catching Weak Specs: `maraca shake`, Proof-Level Mutation (`--mutate`), `requires` Ablation & Couplet (`--couplet`)\n\n`maraca shake` runs **static spec-compliance grading, `[policy]` auditing, and Couplet uniqueness verification (`notrabbits/rattle-couplet` 0.7.0, including `&[u8]` slices)** automatically alongside Rattle compilation, AnTT proof checking, and unit tests. (`maraca audit` remains available as a fast offline/CI supply-chain gate.)\n\nTo test contracts as hard as the code — catching bounds-only promises, `Some N` shadowed-constant patterns, contradictory `requires`, and redundant preconditions — run:\n\n```sh\nmaraca shake --mutate                        # verify + Couplet + body sabotage + requires ablation\nmaraca audit --mutate --couplet --sarif      # GitHub Code Scanning SARIF 2.1.0 (MARACA-MUT-SURVIVED, MARACA-REQ-REDUNDANT, MARACA-COUPLET)\nmaraca audit --protect-specs origin/main     # contract-freeze gate (credit: mysticriverx/maracas)\nmaraca diff --old-dir v1 --new-dir v2 --prove --fail-on-weakening  # live AnTT kernel refinement proofs (~30 ms/obligation)\n```\n\n- **Planted-bug mutation (`--mutate`)** replaces each `pub fn`\'s body in an isolated sandbox (`false`, `None`, `Some(0)`, `0`, `[0; N]`, `Vec::new()`, `{ panic!() }` to catch partial-correctness silent-panic gaps, no-op `{}`, or flipped operators) and re-runs AnTT — automatically scrubbing stale `proofs/*.antt` goal imports so manual proof files never cause false kills, and consuming Preview 3\'s compiler-authoritative `rattle contract-list` JSON v1 (`CONTRACTS-JSON.md`) automatically when available. If a sabotaged mutant still passes, the contract is provably under-specified and `maraca` exits non-zero.\n- **`requires`-clause ablation ("Is it needed?")** drops each `requires { ... }` clause one at a time inside the same warm sandbox and flags redundant preconditions (`MARACA-REQ-REDUNDANT`) whose removal still lets the proof pass.\n- **Static TCB & threat-model audit (`rattle-guard` 0.4.0, `Krshs90/rattle-guard`, MIT):** Runs server-side on every publish (ignoring any uploader-supplied `rattle-guard.toml`): hard-rejects Trojan Source (`RG024`: Bidi overrides, zero-width chars, mixed-script homoglyphs) before compilation, and blocks `full_spec` on vacuous postconditions (`RG001`), contradictory preconditions (`RG002`), vacuous production `panics_only_if { true }` (`RG013`), misleading constructor patterns (`RG021`), or opaque-type equality (`RG027`).\n- **Kernel-checked upgrade refinement (`maraca diff --prove`)** synthesizes contravariant precondition (`old_requires → new_requires`) and covariant postcondition (`old_requires ∧ new_ensures → old_ensures`) obligations and checks them directly in `antt` via `omega`, surfacing concrete kernel counterexamples on unsound weakenings (credit: `dhruvildarji/rattle-audit`).\n\n> **Bring Your Own Compiler:** Rattle\'s compiler is part of what you trust. You never have to rely on prebuilt toolchains — point `MARACA_RATTLE_DIR=/path/to/rattle/rattle` at your own locally bootstrapped checkout of Rattle and `maraca` will use it automatically.\n'))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Zero-Trust Dependency Policies ([policy] / [audit])')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-lead')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Every project can enforce strict, fine-grained trust rules over all direct and transitive dependencies in '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('maraca.toml')
									])),
								$elm$html$Html$text('. A dependency\'s own '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('[policy]')
									])),
								$elm$html$Html$text(' is always ignored — only your root manifest governs the build. Policies are checked automatically on '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('maraca add')
									])),
								$elm$html$Html$text(', '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('build')
									])),
								$elm$html$Html$text(', '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('test')
									])),
								$elm$html$Html$text(', '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('run')
									])),
								$elm$html$Html$text(', '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('shake')
									])),
								$elm$html$Html$text(', and standalone via '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('maraca audit')
									])),
								$elm$html$Html$text('.')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel docs-trust-card')
							]),
						$author$project$Views$renderMarkdown('\n### Trust Levels\n\n| Level | Requirements on Every Dependency (Direct & Transitive) |\n|---|---|\n| `full_spec` | **Strictest bar:** everything in `strict`, **plus** 100% of every crate\'s `pub fn`s must pass **value-level mathematical spec compliance** (`full_spec` — rejecting `bounds_only` / shape-only / one-sided contracts). |\n| `strict` | 0 axioms, 0 holes, 0 unproved, 0 foreign (`extern`), 0 `unsafe`, 0 `#[unconfined]` IO, **and** 100% of every dependency\'s `pub fn`s carry AnTT functional contracts (`requires`/`ensures`). |\n| `full_functional` | 0 axioms, 0 holes, 0 unproved, 0 foreign, **and** 100% of every dependency\'s `pub fn`s carry AnTT functional contracts. |\n| `used_functional` **(default)** | 0 axioms, 0 holes, 0 unproved, 0 foreign, **and every dependency function actually called by your `src/**/*.rt` files must carry functional contracts**. Partially verified crates (e.g., an async runtime) are allowed as long as every function **you** call is functionally proved. |\n| `proved` | 0 axioms, 0 holes, 0 unproved, 0 foreign (Rattle-proved memory-safe & bounds-safe; functional contracts optional). |\n| `permissive` | Allows unproved/compiled-only packages while still reporting every trust assumption in `maraca audit`. |\n\n### Configuring `[policy]` in `maraca.toml`\n\nBoth `[policy]` (snake_case) and `[audit]` (kebab-case, e.g. `allow-axioms`) are accepted:\n\n```toml\n[policy]\nlevel = "used_functional"     # default: full_spec | strict | full_functional | used_functional | proved | permissive\nrequire_same_compiler = true  # enforce "Verified Together" (matching compiler SHA-256)\n\n# Explicit zero-trust allowlists (empty by default = deny all):\nallow_axioms = []             # axiom names (e.g. "Prim.Axiom.lem") or package names\nallow_foreign = []            # packages permitted to use `extern` FFI\nallow_unproved = []           # packages permitted to be unproved (`proved = false`)\nallow_unsafe = []             # packages permitted to contain `unsafe` blocks\nallow_unconfined = []         # packages permitted to declare `#[unconfined]` IO functions\nallow_partial_deps = []       # packages exempt from functional contract checks\ndeny_unsafe = false           # reject `unsafe` even outside `strict` unless allowlisted\ndeny_unconfined = false       # reject `#[unconfined]` even outside `strict` unless allowlisted\n```\n\n### maraca v0.1.26: Online Security Advisories, Auto-Fix & License Policy\n\nmaraca v0.1.26 wires the OSV 1.6.0 advisory feed and license policy directly into the day-to-day workflow:\n\n```sh\nmaraca audit --online --severity high            # advisory gate filtered by severity (informational|low|medium|high|critical)\nmaraca audit --online --severity medium --fix    # safe lowest-patched SemVer auto-upgrades for affected dependencies\nmaraca audit --online --fix --dry-run            # preview every auto-upgrade before touching maraca.toml / maraca.lock\n```\n\n- **Post-`add`/`update` advisory warnings** — `maraca add` and `maraca update` now print security advisory warnings on stderr right after resolving a version, so you see known CVEs (and their lowest-patched fix) at install time instead of at the next audit.\n- **`[policy].allowed_licenses` SPDX allowlist** — an optional SPDX allowlist in `maraca.toml` enforced by `maraca audit`, `maraca add`, and `maraca update`:\n\n```toml\n[policy]\nallowed_licenses = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "MPL-2.0"]\n```\n\n### Example `maraca audit` Output\n\n```text\n==================================================================\n  MARACA ZERO-TRUST AUDIT  (policy: used_functional)\n==================================================================\n  [PASS ✓] rattle_async_core v0.4.0  (partial_functional, 13/37 pub fns proved)\n           call ✓ rattle_async_core::ring_new  (src/main.rt:3 — functionally verified)\n==================================================================\n  Result: PASSED ✓\n==================================================================\n```\n\nOverride the policy on any single run with `maraca audit --level full_spec`, `maraca audit --level strict`, or `maraca audit --mutate --json`.\n\n### Quality Score & `score_tenths` (0–1000)\n\nEvery package\'s deterministic Verification-First Quality Score is served with two precisions: `score` (0–100, whole points) and `score_tenths` (0–1000, one-decimal tenths for exact, tie-free ranking). The invariant `score_tenths / 10 == score` always holds; `score_tenths % 10` acts as a deterministic sub-point tie-breaker.\n\n- `GET /api/v1/seeds/:name/score` — full per-dimension breakdown (`score` + `score_tenths` + `max_score`).\n- `GET /api/v1/rankings?sort=score` — the registry ranking, ordered by `score_tenths` for tie-free placement.\n'))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('maraca.toml Manifest Reference')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel docs-trust-card')
							]),
						$author$project$Views$renderMarkdown('\nNew projects created by `maraca new` or `maraca init` generate **`maraca.toml`** and **`maraca.lock`**. Both `[package]` and `[seed]` headers work interchangeably, and existing projects using `Seed.toml` / `Seed.lock` continue working without changes.\n\n```toml\n[package]\nname = "my_wallet"\nversion = "0.1.0"\nedition = "2026"\nkind = "lib"                  # "lib" (Seed), "bin" (Program), or "root" (AnTT Root)\ndescription = "Formally verified multi-currency wallet with zero-overflow arithmetic."\nlicense = "Apache-2.0"\nrepository = "https://github.com/you/my_wallet"\nkeywords = ["finance", "verified"]\n\n[toolchain]\nrattle = "0.1.0"\nrequire_proved = true\n\n[dependencies]\nfin_money = "^0.2.0"\nsha256 = "^0.2.0"\n\n[policy]\nlevel = "used_functional"\n```\n'))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Proof-Pinned Lockfile (maraca.lock)')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel docs-trust-card')
							]),
						$author$project$Views$renderMarkdown('\n`maraca.lock` (legacy `Seed.lock` still readable) pins the entire transitive dependency graph **alongside its formal verification provenance**: exact versions, tarball or Git commit SHA-256 checksums, `proved` / `axioms` / `proof_holes` counts, and the Stage-5 Rattle compiler SHA-256. Commit `maraca.lock` for runnable Programs and applications; optional for reusable Seeds.\n\n```toml\n# This file is automatically @generated by maraca.\n# It pins exact dependency versions, SHA-256 content digests, and proof provenance.\n# Commit maraca.lock for Programs/applications; optional for libraries.\n\nversion = 1\nrattle_version = "0.1.0"\ncompiler_sha256 = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"\n\n[[package]]\nname = "maraca_core"\nversion = "0.1.0"\nsource = "registry+https://maraca.dev"\nchecksum = "4ccd35f8e5b9fb547c82a8f24059a486bf1ad381492d82b9e7923fa639d8eb70"\nproved = true\naxioms = 0\nproof_holes = 0\ndependencies = []\n```\n\n### Lockfile Commands & Reproducible CI Flags\n\n- `maraca lock` — resolves the transitive graph, verifies every SHA-256 digest and proof status, prunes unreachable entries, and writes canonical `maraca.lock`.\n- `maraca lock --check` — exits `0` iff `maraca.lock` exists and matches `maraca.toml` with zero version, source, checksum, or proof drift (ideal for CI).\n- `--locked` (global flag on `build`, `test`, `run`, `shake`, `audit`, `publish`) — refuses to modify `maraca.lock` and fails loudly with `error[E1002]` on any drift.\n- `--frozen` (global flag) — implies `--locked` and forbids all network access (100% cache-only air-gapped/reproducible builds).\n'))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Quickstart (Zero Runtime Dependencies)')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-lead')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('All '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('maraca')
									])),
								$elm$html$Html$text(' subcommands drive '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('rattle')
									])),
								$elm$html$Html$text(' and '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('antt')
									])),
								$elm$html$Html$text(' natively on both '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('Linux x86-64')
									])),
								$elm$html$Html$text(' and '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('macOS Apple Silicon')
									])),
								$elm$html$Html$text(' — no Bazel, no Homebrew, no Rust, no Python, and no external '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('zstd')
									])),
								$elm$html$Html$text(' required.')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-steps')
							]),
						_List_fromArray(
							[
								A5($author$project$Views$docStep, model.a2, '1', 'Install maraca and the prebuilt Rattle 0.1.0 + AnTT toolchain', 'Downloads the static `maraca` binary (SHA-256 verified) + pre-checked Rattle 0.1.0 bundle for Linux x86-64 or Apple Silicon macOS. On Windows, use the PowerShell installer instead. Or skip prebuilts entirely by setting `MARACA_RATTLE_DIR=/path/to/rattle/rattle`.', 'curl -fsSL https://maraca.dev/install.sh | sh'),
								A5($author$project$Views$docStep, model.a2, '1w', 'Windows: install maraca with PowerShell', 'Same SHA-256-verified prebuilt toolchain for Windows x86-64, installed via the PowerShell one-liner.', 'irm https://maraca.dev/install.ps1 | iex'),
								A5($author$project$Views$docStep, model.a2, '2', 'Create a new Seed, Program, or AnTT Root', 'Generates `maraca.toml` plus starter source, spec, and proof files. Use `--lib` for a library Seed, `--bin` (default) for a runnable Program, or `--root` for a pure AnTT proof library.', 'maraca new my_wallet --lib && cd my_wallet'),
								A5($author$project$Views$docStep, model.a2, '3', 'Add verified dependencies from maraca.dev', 'Fetches and SHA-256 verifies dependencies into `~/.maraca/cache/seeds/`, updates `maraca.lock`, and checks your `[policy]` immediately.', 'maraca add fin_money && maraca add sha256'),
								A5($author$project$Views$docStep, model.a2, '4', 'Prove contracts, run tests, and audit dependencies', 'Proves every AnTT obligation (0 axioms, 0 holes), runs all executable tests, enforces your `[policy]`, and prints a Verification Certificate (~2s incremental).', 'maraca shake && maraca audit'),
								A5($author$project$Views$docStep, model.a2, '5', 'Install verified Rattle Programs from source', 'Downloads, verifies, compiles natively, and installs executable binaries into `~/.local/bin`.', 'maraca install rattle_frost'),
								A5($author$project$Views$docStep, model.a2, '6', 'Benchmark performance & publish hardware-tagged results', 'Runs `benches/bench.rt` natively and prints nanosecond/throughput timings. Pass `--publish` after signing in to attach verified hardware timings to your package page.', 'maraca bench'),
								A5($author$project$Views$docStep, model.a2, '7', 'Sign in and publish your verified package to maraca.dev', 'Create an account at `maraca.dev/#/tokens`, mint a scoped `mrc_...` token, log in, and publish. The registry re-verifies your source tarball and transitive deps inside an isolated x86-64 sandbox.', 'maraca login --token mrc_... && maraca publish')
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Contracts Document API & `maraca capabilities`')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-lead')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Every published version ships a machine-readable '),
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('Contracts Document')
									])),
								$elm$html$Html$text(' — per-'),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('pub fn')
									])),
								$elm$html$Html$text(' '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('requires')
									])),
								$elm$html$Html$text(' / '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('ensures')
									])),
								$elm$html$Html$text(' clauses, their spec-strength grade, IO/FFI capability counts, Couplet uniqueness grades, and mutation-testing kill rate — all for one exact pinned version.')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel docs-trust-card')
							]),
						$author$project$Views$renderMarkdown('\n### `GET /api/v1/seeds/:name/versions/:version/contracts`\n\nReturns the `maraca-contracts-v1` schema for one exact published version (no tarball unpacking, no local toolchain required). `GET /api/v1/seeds/:name/contracts` is a convenience alias that resolves the latest published version.\n\n```sh\ncurl -fsSL "https://maraca.dev/api/v1/seeds/fin_money/versions/0.2.0/contracts"\ncurl -fsSL "https://maraca.dev/api/v1/seeds/fin_money/contracts"          # latest version\n```\n\n| Field | Contents |\n|---|---|\n| `schema` | Always `"maraca-contracts-v1"` — stable, versioned shape |\n| `seed`, `version`, `kind`, `yanked`, `published_at`, `tarball_sha256` | Pinning metadata so CI can fail on drift |\n| `status` | `verified`, `unverified`, or `no_contracts` |\n| `verification` | `proved`, `proof_tier`, `axioms`, `proof_holes`, `compiler_sha256`, Couplet grades, mutation-testing kill rate |\n| `capabilities` | `unconfined_fn_count`, `unsafe_fn_count`, `extern_fn_count`, `foreign_files` — a fast IO/FFI surface audit |\n| `summary` | `pub_fn_count`, `total_fn_count`, `never_panics_fn_count`, `contracted_fn_count`, `full_spec_fn_count`, `bounds_only_fn_count`, `vacuous_fn_count`, `spec_files_count` |\n| `functions[]` | Per-`pub fn` declaration plus `requires` / `ensures` clauses, `strength` grade (`full_spec`, `bounds_only`, `vacuous`, or `none`), the grading `reason`, and `total` / `never_panics` / `unconfined` / `unsafe_fn` flags |\n| `spec_theorems[]` | Public `pub` declarations extracted from `specs/*.antt` (theorem/abbrev signatures your `ensures` clauses lean on) |\n\nThe same document powers the hosted MCP tools **`get_contracts`** (`{"seed": "<name>", "version": "<optional>"}`), **`get_capabilities`** (`{"seed": "<name>", "version": "<optional>"}`), and **`diff_versions`** (`{"seed": "<name>", "from": "<version1>", "to": "<version2>"}`), so agents and CI use one identical shape whether they call REST, MCP, or the CLI. Per-version capabilities are also available at `GET /api/v1/seeds/:name/versions/:version/capabilities` (`maraca-capabilities-v1`).\n\n### `maraca capabilities [path] [--json]`\n\nPrints the local capability surface for a project directory (or the current one) and its resolved dependencies without building: every `#[unconfined]` IO function, `unsafe` block/function, `extern`/FFI declaration, and non-Rattle foreign source file (`.c`/`.h`/`.cpp`/`.s`/`.rs`), explicitly marking unfetched dependencies `unknown` rather than `none`. `maraca add` and `maraca update` also warn on stderr whenever a dependency introduces or gains capabilities.\n\n```sh\nmaraca capabilities                 # human-readable report for the current project + deps\nmaraca capabilities ../my_seed      # any Rattle project directory\nmaraca capabilities --json          # maraca-capabilities-v1 JSON report for CI\n```\n\nUse it as a pre-publish gate or to answer "what does this crate and its dependency closure actually touch outside the kernel?" in one line.\n\n### Related CLI\n\n| Command | Description |\n|---|---|\n| `maraca capabilities [path] [--json]` | Capability surface audit for a local project and deps (`#[unconfined]`, `unsafe`, `extern`, foreign files) |\n| `maraca advisories [seed] [--severity <LVL>] [--json]` | Query live OSV 1.6.0 Security Advisories from maraca.dev (also runs automatically in `maraca audit --online`) |\n| `maraca init [--from <Rattle.json, rattlebell.json, rtly.toml, or Seed.toml>] [--agents] [--ci]` | Migrate an existing manifest into `maraca.toml` without touching source files; `--agents` writes a non-clobbering `AGENTS.md` |\n| `maraca inspect <seed> [--json]` | Print public types, `pub fn`, `requires`/`ensures`, and `specs/*.antt` |\n'))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section'),
						$elm$html$Html$Attributes$id('cargo-rattle')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Use with cargo rattle (RFC 0000 Index)')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-lead')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Upstream '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('cargo rattle')
									])),
								$elm$html$Html$text(' includes '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('maraca')
									])),
								$elm$html$Html$text(' as a built-in known index ('),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('https://maraca.dev/rattle-index/')
									])),
								$elm$html$Html$text('). Set it as your default registry in '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('.rattle/config.toml')
									])),
								$elm$html$Html$text(' (project) or '),
								A2(
								$elm$html$Html$code,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('~/.rattle/config.toml')
									])),
								$elm$html$Html$text(' (global):')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel docs-trust-card')
							]),
						$author$project$Views$renderMarkdown('\n```toml\nregistry.default = "maraca"\n```\n\n### One-off usage without config\n\n```sh\ncargo rattle search --index maraca bech32\ncargo rattle add bech32 --index maraca\ncargo rattle audit --index maraca\n```\n\n### Explicit URL form (any RFC 0000 client)\n\n```sh\ncargo rattle search --index https://maraca.dev/rattle-index/ bech32\ncargo rattle add bech32 --index https://maraca.dev/rattle-index/\n```\n\nThe index serves canonical RFC 0000 JSON Lines records with ETag/304 support and deterministic ZIP 2.0 archives for fast incremental syncs and reproducible builds.\n'))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('docs-section')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h2,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('docs-heading')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('CLI Reference & AI Agent Integration')
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('panel docs-trust-card')
							]),
						$author$project$Views$renderMarkdown('\n### Full Command Reference\n\n| Command | Description |\n|---|---|\n| `maraca new <name> [--lib / --bin / --root]` | Scaffold a new project with `maraca.toml`, specs, and proofs |\n| `maraca init` | Initialize `maraca.toml` in the current directory |\n| `maraca add <name>[@ver]` / `--git <url> --rev <sha>` | Add policy-checked registry or SHA-pinned Git dependencies (v0.1.26: prints security advisory warnings on stderr after resolution) |\n| `maraca build` / `maraca test` / `maraca run` | Native zero-Bazel build, test, and execution (`--workspace` supported) |\n| `maraca shake [--mutate / --couplet / --protect-specs <ref> / --sarif / --workspace / --brief / --recheck-core]` | Full AnTT proof check, Couplet 0.8.0 uniqueness, spec-strength grade, `[policy]` audit, `--mutate` sabotage + `requires` ablation, contract-freeze gate, SARIF 2.1.0, and `antt-core` second kernel |\n| `maraca audit [--level <LVL> / --mutate / --couplet / --protect-specs <ref> / --sarif / --online / --severity <LVL> / --fix / --dry-run / --workspace]` | Fast offline/CI zero-trust policy & contract-strength gate (`full_spec`, `strict`, `full_functional`, `used_functional`, `proved`, `permissive`) + SARIF 2.1.0; v0.1.26: `--online` advisory severity filter, safe lowest-patched auto-upgrades (`--fix`, `--dry-run` preview), and `[policy].allowed_licenses` SPDX enforcement |\n| `maraca diff <pkg> <v1> <v2> [--prove] [--fail-on-weakening]` | Contract-aware SemVer diff + live AnTT kernel refinement proofs (`--prove`, ~30 ms/obligation with concrete counterexamples) |\n| `maraca update [--dry-run / --json]` | Proof-checked SemVer upgrades that automatically block contract weakening (v0.1.26: prints OSV security advisory warnings on stderr after upgrade) |\n| `maraca plan [--json]` | Deterministic topological parallel execution waves for `[workspace]` agent swarms |\n| `maraca impact <member...> [--json]` | Workspace reverse-DAG impact analysis computing transitive downstream dependents in re-verification order |\n| `maraca tree [--io / --json]` | Visual dependency tree with optional `--io` audit scanning `#[unconfined]`, `unsafe`, and `extern` surfaces |\n| `maraca lemmas [query] [--scope all / toolchain / local / deps]` | Search 21,969+ exported AnTT lemmas, theorems, abbrevs, and data types with copy-pasteable `from … use …` imports |\n| `maraca fmt [--check]` / `maraca doc [--html]` | Format `.antt` files and generate contract-first API documentation |\n| `maraca lock [--check / --frozen]` | Generate, refresh, or assert zero drift in proof-pinned `maraca.lock` (`--locked` / `--frozen` work globally) |\n| `maraca doctor [--json]` | Verify toolchain, compiler SHA-256, `antt-core`, lockfile, and formally proved `maraca_planner` ELF |\n| `maraca mcp` | Built-in Model Context Protocol stdio server (15 native tools for AI agents) |\n| `maraca install <program>` | Compile and install a published Program from source (e.g. `maraca install maraca_planner`) |\n| `maraca bench [--publish]` | Run and optionally publish hardware-tagged benchmarks |\n| `maraca search <q>` / `maraca info` / `maraca inspect` | Discover packages and inspect public signatures, contracts, and `specs/*.antt` (registry quality scores expose `score` 0–100 and `score_tenths` 0–1000 via `GET /api/v1/seeds/:name/score` and `GET /api/v1/rankings`) |\n| `maraca publish [--workspace]` / `maraca yank <name>` | Publish verified packages or yank a version you own |\n| `maraca toolchain <install/list/active/package>` | Manage local or prebuilt Rattle + AnTT toolchains |\n| `maraca login` / `maraca whoami` | Authenticate with `maraca.dev` via scoped API token |\n\n### Only Formally Verified Build System (`maraca_core` + `maraca_planner`)\n\n**Bazel is not verified** — **maraca** is the only Rattle build system whose own build-step planner, stale-cache purge invariant, workspace DAG wave scheduler, zero-trust `[policy]` evaluator, and contract-weakening classifier are formally proved in Rattle + AnTT (`maraca_core`, 18/18 `#[total]` public functions functionally verified, 0 axioms, 0 holes) and compiled to a whole-program-verified x86-64 Linux ELF Program (`maraca_planner`, leaving only OS child-process spawning outside Rattle 0.1.0\'s single-process syscall model). Install it to activate verified planning across `maraca plan`, `audit`, `diff`, and `doctor`:\n\n```sh\nmaraca install maraca_planner\nmaraca doctor\n```\n\n### Built for AI Coding Agents, Swarms & CI\n\n- **Built-in MCP Server (`maraca mcp`)** — Zero-dependency JSON-RPC 2.0 stdio server exposing 15 structured tools (`maraca_search`, `maraca_inspect`, `maraca_shake`, `maraca_audit`, `maraca_diff`, `maraca_plan`, `maraca_impact`, `maraca_tree`, `maraca_lemmas`, `maraca_doc`, `maraca_doctor`, `maraca_lock`, `maraca_check_advisories`, `maraca_verify_log`, `maraca_capabilities`) directly to Claude Code, Cursor, Codex, and Antigravity.\n- **Hosted Remote MCP (13 tools)** — Zero-auth Streamable HTTP server at `https://maraca.dev/mcp` exposing 13 read-only tools (`maraca_search_seeds`, `maraca_get_seed`, `maraca_get_score`, `maraca_rankings`, `maraca_get_interface`, `maraca_list_toolchains`, `maraca_verify_log`, `check_advisories`, `rewrite_list_targets`, `rewrite_get_target`, `get_contracts`, `get_capabilities`, `diff_versions`). Try the Interactive Stack Builder at [/#/builder](/#/builder) for multi-package dependency planning.\n- **Contracts Documents & Capability Audits (`maraca capabilities`)** — `maraca capabilities [path] [--json]` prints every `#[unconfined]` IO entrypoint, `unsafe`/`extern` surface, and non-Rattle foreign file across the local crate and its dependencies without building (and `add`/`update` warn on capability gains); per-version contracts & capability counts ship over REST at `GET /api/v1/seeds/:name/versions/:version/contracts` (`maraca-contracts-v1`) and per-version capabilities at `GET /api/v1/seeds/:name/versions/:version/capabilities` (`maraca-capabilities-v1`), available via REST, the hosted MCP tool `get_contracts`, and `maraca capabilities`.\n- **Instant AnTT Theorem Search (`maraca lemmas`)** — Indexes 21,969+ exported AnTT lemmas across `std.*`, `native.*`, `Rattle.core.*`, `Rattle.std.*`, and workspace deps in `<0.1s` with copy-pasteable `from … use …` imports.\n- **Dependency I/O Auditing & Impact Analysis (`maraca tree --io`, `maraca impact`)** — Inspect transitive `#[unconfined]`/`unsafe`/`extern` capability surfaces and compute exact downstream re-verification plans for monorepo edits.\n- **Parallel Swarm Waves (`maraca plan --json`)** — Computes level-order topological waves for `[workspace]` repositories so multi-agent swarms can prove and test independent crates concurrently.\n- **GitHub Actions CI (`apenugon/maraca@main`)** — Built-in composite CI action (`action.yml`) installing `maraca` + the pinned Rattle 0.1.0 toolchain with caching and deterministic reproducible publish tarballs (`mtime=0`, sorted entries, `uid/gid=0`).\n- **`/llms.txt` & `/skill.md`** — Live registry catalog and ready-to-load Agent Skill at `https://maraca.dev/llms.txt` and `https://maraca.dev/skill.md`.\n- **Structured JSON & Compact Diagnostics** — Pass `--json` to `search`, `info`, `inspect`, `shake`, `audit`, `diff`, `update`, `plan`, `impact`, `tree`, `lemmas`, `doctor`, `bench`, `add`, and `publish`, and `maraca shake --brief` for token-efficient file:line proof goals.\n'))
					]))
			]));
};
var $author$project$Types$GoldDomainFilterChanged = function (a) {
	return {$: 49, a: a};
};
var $elm$core$Maybe$andThen = F2(
	function (callback, maybeValue) {
		if (!maybeValue.$) {
			var value = maybeValue.a;
			return callback(value);
		} else {
			return $elm$core$Maybe$Nothing;
		}
	});
var $elm$core$String$fromList = _String_fromList;
var $author$project$Views$isRatioChar = function (c) {
	return $elm$core$Char$isDigit(c) || (c === '.');
};
var $author$project$Views$takeWhile = F2(
	function (pred, chars) {
		if (chars.b) {
			var x = chars.a;
			var xs = chars.b;
			return pred(x) ? A2(
				$elm$core$List$cons,
				x,
				A2($author$project$Views$takeWhile, pred, xs)) : _List_Nil;
		} else {
			return _List_Nil;
		}
	});
var $elm$core$String$foldr = _String_foldr;
var $elm$core$String$toList = function (string) {
	return A3($elm$core$String$foldr, $elm$core$List$cons, _List_Nil, string);
};
var $author$project$Views$validateRatioToken = function (token) {
	return $elm$core$String$isEmpty(token) ? $elm$core$Maybe$Nothing : $elm$core$Maybe$Just(token);
};
var $elm$core$String$words = _String_words;
var $author$project$Views$leadingRatioToken = function (rest) {
	return A2(
		$elm$core$Maybe$andThen,
		A2(
			$elm$core$Basics$composeR,
			$elm$core$String$toList,
			A2(
				$elm$core$Basics$composeR,
				$author$project$Views$takeWhile($author$project$Views$isRatioChar),
				A2($elm$core$Basics$composeR, $elm$core$String$fromList, $author$project$Views$validateRatioToken))),
		$elm$core$List$head(
			$elm$core$String$words(rest)));
};
var $elm$core$String$toFloat = _String_toFloat;
var $author$project$Views$benchmarkHighlightIsDisplayable = function (highlight) {
	var trimmed = $elm$core$String$trim(highlight);
	return $elm$core$String$isEmpty(trimmed) ? false : A2(
		$elm$core$Maybe$withDefault,
		false,
		A2(
			$elm$core$Maybe$map,
			function (r) {
				return r > 0;
			},
			A2(
				$elm$core$Maybe$andThen,
				$elm$core$String$toFloat,
				$author$project$Views$leadingRatioToken(
					$elm$core$String$trim(
						A2(
							$elm$core$Maybe$withDefault,
							'',
							$elm$core$List$head(
								A2(
									$elm$core$List$drop,
									1,
									A2($elm$core$String$split, ':', trimmed)))))))));
};
var $elm$html$Html$details = _VirtualDom_node('details');
var $author$project$Views$gradeClass = function (grade) {
	switch (grade) {
		case 'A+':
			return 'grade-pill grade-a-plus';
		case 'A':
			return 'grade-pill grade-a';
		case 'B':
			return 'grade-pill grade-b';
		default:
			return 'grade-pill';
	}
};
var $elm$html$Html$summary = _VirtualDom_node('summary');
var $author$project$Views$goldPackageCard = F2(
	function (copiedCmd, pkg) {
		var copyCmd = 'maraca add ' + pkg.bs;
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel gold-card')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('gold-head')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									A2($elm$html$Html$Attributes$style, 'display', 'flex'),
									A2($elm$html$Html$Attributes$style, 'align-items', 'center'),
									A2($elm$html$Html$Attributes$style, 'flex-wrap', 'wrap'),
									A2($elm$html$Html$Attributes$style, 'gap', '6px')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('gold-rank')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(
											'#' + $elm$core$String$fromInt(pkg.ee))
										])),
									A2(
									$elm$html$Html$a,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('gold-name'),
											$elm$html$Html$Attributes$href('/seeds/' + pkg.bs)
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(pkg.bs)
										])),
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('pkg-ver')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('v' + pkg.b0)
										])),
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class(
											$author$project$Views$gradeClass(pkg.aI))
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(pkg.aI)
										])),
									pkg.fH ? A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('badge-zero-sorry')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Zero-Sorry')
										])) : $elm$html$Html$text(''),
									((!$elm$core$String$isEmpty(pkg.bv)) && (pkg.bv !== 'maraca-registry')) ? A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('badge-external')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('@' + pkg.bv)
										])) : $elm$html$Html$text('')
								])),
							A2($author$project$Views$copySnippet, copiedCmd, copyCmd)
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('gold-meta')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(pkg.c_),
							$elm$html$Html$text(' · '),
							$elm$html$Html$text(pkg.ag),
							$elm$html$Html$text(' · '),
							$elm$html$Html$text(
							$elm$core$String$fromInt(pkg.eO) + '/100')
						])),
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('gold-desc')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(pkg.aw)
						])),
					$author$project$Views$benchmarkHighlightIsDisplayable(pkg.cm) ? A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('gold-benchmark')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Benchmark: ' + pkg.cm)
						])) : $elm$html$Html$text(''),
					A2(
					$elm$html$Html$details,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('gold-why')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$summary,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('Why Gold Standard?')
								])),
							A2(
							$elm$html$Html$p,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text(pkg.fF)
								]))
						]))
				]));
	});
var $elm$core$List$sort = function (xs) {
	return A2($elm$core$List$sortBy, $elm$core$Basics$identity, xs);
};
var $author$project$Views$goldView = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container dir-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('dir-header')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h1,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-title')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Gold Standard Top 50 Post-Stdlib Verified Stack')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-sub')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Curated domain-specific Rattle packages: machine-checked, zero-sorry-capable, axiom-free verified dependencies.')
							]))
					])),
				function () {
				var _v0 = model.bd;
				if (_v0.$ === 1) {
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('state-box')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Loading gold standard data…')
							]));
				} else {
					var gold = _v0.a;
					var filteredPkgs = (model.be === 'All') ? gold.bw : A2(
						$elm$core$List$filter,
						function (p) {
							return _Utils_eq(p.c_, model.be);
						},
						gold.bw);
					var domains = $elm$core$List$sort(
						$elm$core$Dict$keys(gold.c$));
					return A2(
						$elm$html$Html$div,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '2rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Ecosystem Headline Stats')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('stat-grid')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Total Seeds')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(gold.c6))
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Total Versions')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(gold.c7))
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Benchmarks')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(gold.c4))
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('stat-card')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-label')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Downloads')
															])),
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('stat-value')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$elm$core$String$fromInt(gold.c5))
															]))
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('panel'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '2rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Domain Filter')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('filter-chips')
											]),
										A2(
											$elm$core$List$map,
											function (d) {
												return A3($author$project$Views$filterChip, d, model.be, $author$project$Types$GoldDomainFilterChanged);
											},
											A2($elm$core$List$cons, 'All', domains)))
									])),
								$elm$core$List$isEmpty(filteredPkgs) ? A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('state-box')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('No packages in this domain yet.')
									])) : A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('gold-list')
									]),
								A2(
									$elm$core$List$map,
									$author$project$Views$goldPackageCard(model.a2),
									filteredPkgs))
							]));
				}
			}()
			]));
};
var $author$project$Views$compactRow = function (s) {
	return A2(
		$elm$html$Html$a,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('compact-row'),
				$elm$html$Html$Attributes$href(
				$author$project$Views$routeToHash(
					$author$project$Types$SeedDetail(s.bs))),
				$elm$html$Html$Events$onClick(
				$author$project$Types$NavigateTo(
					$author$project$Types$SeedDetail(s.bs)))
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('compact-row-main')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('compact-row-top')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('pkg-name')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(s.bs)
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('pkg-ver')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('v' + s.bo)
									])),
								$author$project$Views$proofInlineSummary(s),
								$author$project$Views$speedPillSummary(s)
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('compact-row-desc')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(s.aw)
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('compact-row-right')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('row-stat-primary')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								(s.ax === 'root') ? ($author$project$Views$formatCount(s.bT) + ' decls') : ($elm$core$String$fromInt(s.bT) + ' tests'))
							])),
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('row-stat-sub')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(
								$author$project$Views$formatCount(s.Q) + ' dl')
							]))
					]))
			]));
};
var $author$project$Views$featuredProgramCard = F2(
	function (copiedCmd, s) {
		var shortDesc = ($elm$core$String$length(s.aw) > 118) ? (A2($elm$core$String$left, 115, s.aw) + '…') : s.aw;
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel docs-concept-card'),
					A2($elm$html$Html$Attributes$style, 'display', 'flex'),
					A2($elm$html$Html$Attributes$style, 'flex-direction', 'column'),
					A2($elm$html$Html$Attributes$style, 'justify-content', 'space-between'),
					A2($elm$html$Html$Attributes$style, 'gap', '8px')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_Nil,
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('docs-concept-head'),
									A2($elm$html$Html$Attributes$style, 'justify-content', 'space-between'),
									A2($elm$html$Html$Attributes$style, 'margin-bottom', '6px')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$a,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$href('#/seeds/' + s.bs),
											$elm$html$Html$Events$onClick(
											$author$project$Types$NavigateTo(
												$author$project$Types$SeedDetail(s.bs))),
											A2($elm$html$Html$Attributes$style, 'text-decoration', 'none')
										]),
									_List_fromArray(
										[
											A2(
											$elm$html$Html$h3,
											_List_fromArray(
												[
													$elm$html$Html$Attributes$class('docs-concept-title')
												]),
											_List_fromArray(
												[
													$elm$html$Html$text(s.bs)
												]))
										])),
									$author$project$Views$proofInlineSummary(s)
								])),
							A2(
							$elm$html$Html$p,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('docs-concept-body'),
									A2($elm$html$Html$Attributes$style, 'margin-bottom', '8px'),
									A2($elm$html$Html$Attributes$style, 'font-size', '13px')
								]),
							_List_fromArray(
								[
									$elm$html$Html$text(shortDesc)
								]))
						])),
					A2($author$project$Views$copySnippet, copiedCmd, 'maraca install ' + s.bs)
				]));
	});
var $author$project$Views$homeSpeedRow = function (item) {
	return A2(
		$elm$html$Html$tr,
		_List_Nil,
		_List_fromArray(
			[
				A2(
				$elm$html$Html$td,
				_List_Nil,
				_List_fromArray(
					[
						A2(
						$elm$html$Html$a,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('pkg-name'),
								$elm$html$Html$Attributes$href(
								$author$project$Views$routeToHash(
									$author$project$Types$SeedDetail(item.aP))),
								$elm$html$Html$Events$onClick(
								$author$project$Types$NavigateTo(
									$author$project$Types$SeedDetail(item.aP)))
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(item.aP)
							])),
						A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('pkg-ver'),
								A2($elm$html$Html$Attributes$style, 'margin-left', '0.4rem')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('v' + item.bJ)
							]))
					])),
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mono')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(item.bb)
					])),
				A2(
				$elm$html$Html$td,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('mono')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						_Utils_ap(
							$author$project$Views$formatLatency(item.bt),
							function () {
								var _v0 = item.bU;
								if (!_v0.$) {
									var mb = _v0.a;
									return ' · ' + $author$project$Views$formatThroughput(mb);
								} else {
									return '';
								}
							}()))
					])),
				A2(
				$elm$html$Html$td,
				_List_Nil,
				_List_fromArray(
					[
						function () {
						var _v1 = item.bN;
						if (!_v1.$) {
							var sx = _v1.a;
							return A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class(
										(sx >= 1.0) ? 'proof-inline proof-ok' : 'proof-inline proof-warn')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(
										'⚡ ' + ($author$project$Views$format2(sx) + ('×' + ($elm$core$String$isEmpty(item.aX) ? '' : (' vs ' + item.aX)))))
									]));
						} else {
							return A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('muted-cell')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('—')
									]));
						}
					}()
					]))
			]));
};
var $author$project$Types$FilterByKeyword = F2(
	function (a, b) {
		return {$: 18, a: a, b: b};
	});
var $author$project$Views$topicTile = F3(
	function (targetRoute, kw, desc) {
		return A2(
			$elm$html$Html$button,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('topic-tile'),
					$elm$html$Html$Attributes$type_('button'),
					$elm$html$Html$Events$onClick(
					A2($author$project$Types$FilterByKeyword, targetRoute, kw))
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('topic-name')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('#' + kw)
						])),
					A2(
					$elm$html$Html$span,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('topic-desc')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text(desc)
						]))
				]));
	});
var $author$project$Views$homeView = function (model) {
	var rootLibs = A2(
		$elm$core$List$filter,
		function (s) {
			return s.ax === 'root';
		},
		model.ap);
	var programSeeds = A2(
		$elm$core$List$filter,
		function (s) {
			return s.ax === 'bin';
		},
		model.ap);
	var h = model.bi;
	var featuredNames = _List_fromArray(
		['vhs_rattle', 'pbr_rattle', 'markitdown_rattle', 'moviepy_rattle', 'merm', 'maraca_planner', 'rattle_mlkem', 'rattle_serve', 'velocity']);
	var featuredPrograms = A2(
		$elm$core$List$take,
		6,
		A2(
			$elm$core$List$filterMap,
			function (nm) {
				return $elm$core$List$head(
					A2(
						$elm$core$List$filter,
						function (s) {
							return _Utils_eq(s.bs, nm);
						},
						programSeeds));
			},
			featuredNames));
	var codeSeeds = A2(
		$elm$core$List$filter,
		function (s) {
			return s.ax === 'lib';
		},
		model.ap);
	return A2(
		$elm$html$Html$div,
		_List_Nil,
		_List_fromArray(
			[
				A2(
				$elm$html$Html$section,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('hero-band')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('hero-inner')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('hero-left')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h1,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('hero-heading')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Install Rattle in 30 seconds.')
											])),
										A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('hero-lead')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('hero-ext-link'),
														$elm$html$Html$Attributes$href('https://github.com/anthropics/rattle'),
														$elm$html$Html$Attributes$target('_blank')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Rattle')
													])),
												$elm$html$Html$text(' is Anthropic\'s new Rust-like language where the compiler mathematically proves your code correct down to x86-64 Linux machine code. Building it from source takes 4–6 hours — '),
												A2(
												$elm$html$Html$strong,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('maraca')
													])),
												$elm$html$Html$text(' downloads the prebuilt compiler, prover, and package manager in one command.')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('hero-install-block')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('hero-install-label')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('1. Download maraca + Rattle 0.1.0 (x86-64 Linux · macOS Apple Silicon)')
													])),
												A2($author$project$Views$copySnippet, model.a2, 'curl -fsSL https://maraca.dev/install.sh | sh'),
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('hero-install-sub')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('On Linux x86-64: '),
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('zero external dependencies')
															])),
														$elm$html$Html$text(' (static '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca')
															])),
														$elm$html$Html$text(' + static Stage-5 '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('rattle')
															])),
														$elm$html$Html$text(' + '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('antt')
															])),
														$elm$html$Html$text('; no Bazel, no gcc, no zstd; ~2s builds). On Apple Silicon macOS: '),
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('prebuilt 77 MB bundle')
															])),
														$elm$html$Html$text(' via '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('hero-ext-link'),
																$elm$html$Html$Attributes$href('https://github.com/jiayaoqijia/rattle-arm'),
																$elm$html$Html$Attributes$target('_blank')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('jiayaoqijia/rattle-arm')
															])),
														$elm$html$Html$text(' (zero Homebrew, zero Rust, zero Bazel — '),
														A2(
														$elm$html$Html$a,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('hero-ext-link'),
																$elm$html$Html$Attributes$href('/toolchains'),
																$elm$html$Html$Events$onClick(
																$author$project$Types$NavigateTo($author$project$Types$Toolchains))
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('details')
															])),
														$elm$html$Html$text(').')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('hero-links-row')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('btn-gold'),
														$elm$html$Html$Attributes$href('/toolchains'),
														$elm$html$Html$Events$onClick(
														$author$project$Types$NavigateTo($author$project$Types$Toolchains))
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Toolchain Tarball')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('btn-outline-light'),
														$elm$html$Html$Attributes$href('https://github.com/apenugon/maraca'),
														$elm$html$Html$Attributes$target('_blank')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('maraca CLI ↗')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('btn-outline-light'),
														$elm$html$Html$Attributes$href('/#/builder'),
														$elm$html$Html$Events$onClick(
														$author$project$Types$NavigateTo(
															$author$project$Types$BuilderRoute(_List_Nil))),
														$elm$html$Html$Attributes$title('Pick verified packages and copy ready-to-paste install snippets')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Stack Builder')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('btn-outline-light'),
														$elm$html$Html$Attributes$href('https://github.com/apenugon/maraca-registry'),
														$elm$html$Html$Attributes$target('_blank')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('maraca.dev Source ↗')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('btn-outline-light'),
														$elm$html$Html$Attributes$href('https://github.com/anthropics/rattle'),
														$elm$html$Html$Attributes$target('_blank')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Rattle Repo ↗')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('hero-star-link'),
														$elm$html$Html$Attributes$href('https://github.com/apenugon/maraca'),
														$elm$html$Html$Attributes$target('_blank'),
														$elm$html$Html$Attributes$rel('noopener'),
														$elm$html$Html$Attributes$title('Star maraca on GitHub')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('★ Star maraca on GitHub ↗')
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('hero-quickstart-card')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('hero-qs-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('hero-qs-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('2. Build & prove your first program')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('hero-qs-link'),
														$elm$html$Html$Attributes$href('/quickstart'),
														$elm$html$Html$Events$onClick(
														$author$project$Types$NavigateTo($author$project$Types$QuickStart))
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Full guide →')
													]))
											])),
										A2(
										$elm$html$Html$pre,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('hero-qs-code')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('# Create a new Rattle project\n' + ('maraca new hello_rattle && cd hello_rattle\n\n' + ('# Prove the addition contract & run tests\n' + ('maraca shake\n\n' + ('# Run your verified binary\n' + 'maraca run')))))
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('hero-qs-foot')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$span,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('Everything below is already proved & ready to import.')
													]))
											]))
									]))
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('stats-ribbon')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('stats-ribbon-inner')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item'),
										$elm$html$Html$Attributes$href('/seeds'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$SeedsList))
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(h.e9))
											])),
										$elm$html$Html$text(' Seeds (libraries)')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-dot')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item'),
										$elm$html$Html$Attributes$href('/programs'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$Programs))
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(h.fc))
											])),
										$elm$html$Html$text(' Programs (maraca install)')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-dot')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item'),
										$elm$html$Html$Attributes$href('/roots'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$Roots))
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(h.fe))
											])),
										$elm$html$Html$text(' AnTT Roots')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-dot')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item ribbon-ok')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(h.fB) + ('/' + $elm$core$String$fromInt(h.fg)))
											])),
										$elm$html$Html$text(' Verified Together')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-dot')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$author$project$Views$formatCount(h.fa))
											])),
										$elm$html$Html$text(' downloads')
									]))
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('container home-body')
					]),
				_List_fromArray(
					[
						$elm$core$List$isEmpty(featuredPrograms) ? $elm$html$Html$text('') : A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-panel'),
								A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel-head')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Featured Verified Programs (Zero-Dependency Static Binaries)')
											])),
										A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-more'),
												$elm$html$Html$Attributes$href('/programs'),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo($author$project$Types$Programs))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(
												'All ' + ($elm$core$String$fromInt(
													$elm$core$List$length(programSeeds)) + ' programs →'))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('docs-compare-grid'),
										A2($elm$html$Html$Attributes$style, 'padding', '1rem')
									]),
								A2(
									$elm$core$List$map,
									$author$project$Views$featuredProgramCard(model.a2),
									featuredPrograms))
							])),
						function () {
						var _v0 = model.bp;
						if (!_v0.$) {
							var lb = _v0.a;
							var topFast = A2(
								$elm$core$List$take,
								6,
								A2(
									$elm$core$List$filter,
									function (e) {
										return !_Utils_eq(e.bN, $elm$core$Maybe$Nothing);
									},
									lb.aG));
							return $elm$core$List$isEmpty(topFast) ? $elm$html$Html$text('') : A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$h2,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('dir-panel-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														'⚡ Speed Benchmarks — ' + ($elm$core$String$fromInt(lb.dj) + ' Formally Verified Seeds Faster Than or Matching Rust & C'))
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('dir-panel-more'),
														$elm$html$Html$Attributes$href('/benchmarks'),
														$elm$html$Html$Events$onClick(
														$author$project$Types$NavigateTo($author$project$Types$Benchmarks))
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														'Full leaderboard (' + ($elm$core$String$fromInt(lb.co) + ' seeds) →'))
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('table-wrap')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$table,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('data-table')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$thead,
														_List_Nil,
														_List_fromArray(
															[
																A2(
																$elm$html$Html$tr,
																_List_Nil,
																_List_fromArray(
																	[
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Seed')
																			])),
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Function')
																			])),
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('Rattle')
																			])),
																		A2(
																		$elm$html$Html$th,
																		_List_Nil,
																		_List_fromArray(
																			[
																				$elm$html$Html$text('vs External Library')
																			]))
																	]))
															])),
														A2(
														$elm$html$Html$tbody,
														_List_Nil,
														A2($elm$core$List$map, $author$project$Views$homeSpeedRow, topFast))
													]))
											]))
									]));
						} else {
							return $elm$html$Html$text('');
						}
					}(),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-panel'),
								A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel-head')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Why maraca?')
											])),
										A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-more'),
												$elm$html$Html$Attributes$href('/docs'),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo($author$project$Types$QuickStart))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Architecture, lockfile & policy docs →')
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('docs-compare-grid'),
										A2($elm$html$Html$Attributes$style, 'padding', '1rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-lib')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('native')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Zero Runtime Dependencies')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Drives '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('rattle')
															])),
														$elm$html$Html$text(' and '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('antt')
															])),
														$elm$html$Html$text(' natively on Linux x86-64 and Apple Silicon macOS — no Bazel, Homebrew, Rust, Python, or external '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('zstd')
															])),
														$elm$html$Html$text(' (~2s incremental builds).')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-bin')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('proved')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Only Formally Verified Build System')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Bazel is not verified — '),
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca')
															])),
														$elm$html$Html$text(' is the only Rattle build system whose planner, cache invalidation, workspace DAG waves, '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('[policy]')
															])),
														$elm$html$Html$text(' audit, and contract diffs are formally proved in Rattle ('),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca_core')
															])),
														$elm$html$Html$text(' + ELF '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca_planner')
															])),
														$elm$html$Html$text(').')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-root')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('lockfile')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Proof-Pinned maraca.lock')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Pins exact versions, tarball/Git SHA-256 checksums, proof certificates, and Stage-5 compiler SHA-256. Enforce zero drift in CI via '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca lock --check')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('--locked')
															])),
														$elm$html$Html$text(', and offline '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('--frozen')
															])),
														$elm$html$Html$text('.')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-lib')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('policy')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Call-Site [policy] Auditing')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Default '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('used_functional')
															])),
														$elm$html$Html$text(' policy lets you safely adopt partially verified crates as long as every function you call has AnTT contracts — or tighten to '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('strict')
															])),
														$elm$html$Html$text(' + '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('--recheck-core')
															])),
														$elm$html$Html$text('.')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-bin')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('semver')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Proof-Checked SemVer')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca diff --fail-on-weakening')
															])),
														$elm$html$Html$text(' and '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca update')
															])),
														$elm$html$Html$text(' automatically block dependency upgrades that weaken '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('ensures')
															])),
														$elm$html$Html$text(', add '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('requires')
															])),
														$elm$html$Html$text(', or introduce vacuous specs.')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-root')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('agents')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Built for Humans & Swarms')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Native 9-tool MCP server ('),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca mcp')
															])),
														$elm$html$Html$text('), '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('[workspace]')
															])),
														$elm$html$Html$text(' parallel swarm waves ('),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca plan --json')
															])),
														$elm$html$Html$text('), '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('apenugon/setup-maraca@v1')
															])),
														$elm$html$Html$text(', and '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('MARACA_RATTLE_DIR')
															])),
														$elm$html$Html$text(' BYO compiler.')
													]))
											]))
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-panel'),
								A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel-head')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Zero-Trust Registry Verification — What maraca.dev Checks on Every Publish')
											])),
										A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-more'),
												$elm$html$Html$Attributes$href('/docs'),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo($author$project$Types$QuickStart))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Verification tiers & --mutate →')
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('docs-compare-grid'),
										A2($elm$html$Html$Attributes$style, 'padding', '1rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-lib'),
																A2($elm$html$Html$Attributes$style, 'flex-shrink', '0')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('01')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Offline Sandbox Re-Build')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('We never trust client-submitted badges. Every publish is unpacked in a network-disabled, memory- and time-capped sandbox, recompiled from source, proved by Rattle + AnTT, and unit-tested before acceptance.')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-bin'),
																A2($elm$html$Html$Attributes$style, 'flex-shrink', '0')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('02')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Transitive Closure Pinning')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Every package and all transitive dependencies are staged together and verified under the identical Stage-5 compiler SHA-256 ('),
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('✓ Verified Together (N)')
															])),
														$elm$html$Html$text('), ruling out interface skew.')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-root'),
																A2($elm$html$Html$Attributes$style, 'flex-shrink', '0')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('03')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Zero Axioms & Zero Holes Gate')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Every '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('.antt')
															])),
														$elm$html$Html$text(' file in '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('specs/')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('proofs/')
															])),
														$elm$html$Html$text(', and '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('lemmas/')
															])),
														$elm$html$Html$text(' is statically audited for admitted axioms, '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('?')
															])),
														$elm$html$Html$text(' proof holes, and unproved modules — any hole rejects the upload.')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-lib'),
																A2($elm$html$Html$Attributes$style, 'flex-shrink', '0')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('04')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Value-Level Spec Grading')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('No inflated badges. Every '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('pub fn')
															])),
														$elm$html$Html$text(' is graded against '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('specs/*.antt')
															])),
														$elm$html$Html$text(' to separate '),
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('★ Fully Spec-Verified')
															])),
														$elm$html$Html$text(' from '),
														A2(
														$elm$html$Html$strong,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('◐ Partial (Bounds & Safety)')
															])),
														$elm$html$Html$text(', listing every weak function publicly.')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-bin'),
																A2($elm$html$Html$Attributes$style, 'flex-shrink', '0')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('05')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Proof Mutation Testing')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Run '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('maraca shake --mutate')
															])),
														$elm$html$Html$text(' to sabotage every '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('pub fn')
															])),
														$elm$html$Html$text(' body ('),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('false')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('None')
															])),
														$elm$html$Html$text(', '),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('0')
															])),
														$elm$html$Html$text(', flipped ops) under AnTT — proving your contracts reject broken code.')
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('panel docs-concept-card')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-head')
													]),
												_List_fromArray(
													[
														A2(
														$elm$html$Html$span,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('kind-pill kind-root'),
																A2($elm$html$Html$Attributes$style, 'flex-shrink', '0')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('06')
															])),
														A2(
														$elm$html$Html$h3,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$class('docs-concept-title')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Transparent Scope Disclosure')
															]))
													])),
												A2(
												$elm$html$Html$p,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('docs-concept-body')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Every package page separates what AnTT mathematically proved from what remains outside the kernel ('),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text('#[unconfined]')
															])),
														$elm$html$Html$text(' syscalls, bounds-only functions, or tests) so you audit trust in seconds.')
													]))
											]))
									]))
							])),
						$elm$core$List$isEmpty(programSeeds) ? $elm$html$Html$text('') : A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-panel'),
								A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel-head')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Runnable Rattle Programs (built from source via maraca install)')
											])),
										A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-more'),
												$elm$html$Html$Attributes$href('/programs'),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo($author$project$Types$Programs))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(
												'View all ' + ($elm$core$String$fromInt(
													$elm$core$List$length(programSeeds)) + ' →'))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('pkg-list')
									]),
								A2(
									$elm$core$List$map,
									$author$project$Views$compactRow,
									A2($elm$core$List$take, 6, programSeeds)))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('home-columns')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$h2,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('dir-panel-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Verified Rattle Seeds')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('dir-panel-more'),
														$elm$html$Html$Attributes$href('/seeds'),
														$elm$html$Html$Events$onClick(
														$author$project$Types$NavigateTo($author$project$Types$SeedsList))
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														'View all ' + ($elm$core$String$fromInt(
															$elm$core$List$length(codeSeeds)) + ' →'))
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('pkg-list')
											]),
										$elm$core$List$isEmpty(codeSeeds) ? _List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('pkg-empty')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Loading seeds…')
													]))
											]) : A2(
											$elm$core$List$map,
											$author$project$Views$compactRow,
											A2($elm$core$List$take, 9, codeSeeds)))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-head')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$h2,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('dir-panel-title')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('AnTT Mathlib & Logic Roots')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('dir-panel-more'),
														$elm$html$Html$Attributes$href('/roots'),
														$elm$html$Html$Events$onClick(
														$author$project$Types$NavigateTo($author$project$Types$Roots))
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														'View all ' + ($elm$core$String$fromInt(
															$elm$core$List$length(rootLibs)) + ' →'))
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('pkg-list')
											]),
										$elm$core$List$isEmpty(rootLibs) ? _List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('pkg-empty')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Loading AnTT roots…')
													]))
											]) : A2(
											$elm$core$List$map,
											$author$project$Views$compactRow,
											A2($elm$core$List$take, 9, rootLibs)))
									]))
							])),
						A2(
						$elm$html$Html$section,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('topics-section')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-panel-head')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('dir-panel-title')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Browse by Topic')
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('topics-grid')
									]),
								_List_fromArray(
									[
										A3($author$project$Views$topicTile, $author$project$Types$SeedsList, 'finance', 'Verified money, ledgers & settlement'),
										A3($author$project$Views$topicTile, $author$project$Types$SeedsList, 'allocation', 'Hamilton largest-remainder proofs'),
										A3($author$project$Views$topicTile, $author$project$Types$SeedsList, 'ledger', 'Double-entry AllCurZero invariants'),
										A3($author$project$Views$topicTile, $author$project$Types$SeedsList, 'lots', 'FIFO / LIFO / HIFO cost basis'),
										A3($author$project$Views$topicTile, $author$project$Types$Roots, 'mathlib', 'Core AnTT stdlib, algebra & analysis'),
										A3($author$project$Views$topicTile, $author$project$Types$Roots, 'cubical', 'Cubical HoTT, HITs & univalence'),
										A3($author$project$Views$topicTile, $author$project$Types$Roots, 'reals', 'Constructive & classical real numbers'),
										A3($author$project$Views$topicTile, $author$project$Types$Roots, 'seplogic', 'Iris separation logic & ownership')
									]))
							]))
					]))
			]));
};
var $author$project$Views$rankingsView = function (model) {
	var filtered = function (xs) {
		return model.aV ? A2(
			$elm$core$List$filter,
			function (s) {
				return !s.bW;
			},
			xs) : xs;
	}(model.az);
	var cdCount = $elm$core$List$length(
		A2(
			$elm$core$List$filter,
			function (s) {
				return (s.aI === 'C') || (s.aI === 'D');
			},
			model.ap));
	var bCount = $elm$core$List$length(
		A2(
			$elm$core$List$filter,
			function (s) {
				return s.aI === 'B';
			},
			model.ap));
	var aPlusCount = $elm$core$List$length(
		A2(
			$elm$core$List$filter,
			function (s) {
				return s.aI === 'A+';
			},
			model.ap));
	var aCount = $elm$core$List$length(
		A2(
			$elm$core$List$filter,
			function (s) {
				return s.aI === 'A';
			},
			model.ap));
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container dir-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('dir-header')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$h1,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-title')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Quality Score Rankings')
									])),
								A2(
								$elm$html$Html$p,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('dir-sub')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Every Rattle package scored 0–100 on Verification (/45), Audit & Closure (/25), Rigor & Benchmarks (/15), and Ecosystem (/15) — with score_tenths 0–1000 tenths precision for tie-free ranking. '),
										A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$href('/api/v1/rankings?sort=score'),
												$elm$html$Html$Attributes$target('_blank')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('JSON API ↗')
											]))
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								A2($elm$html$Html$Attributes$style, 'min-width', '260px')
							]),
						_List_fromArray(
							[
								A2($author$project$Views$copySnippet, model.a2, 'maraca rankings --limit 25')
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('stats-ribbon'),
						A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem'),
						A2($elm$html$Html$Attributes$style, 'border-radius', '8px')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('stats-ribbon-inner')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$span,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('score-pill score-pill-a'),
												A2($elm$html$Html$Attributes$style, 'margin-right', '0.4rem')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('A+')
											])),
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(aPlusCount))
											])),
										$elm$html$Html$text(' (90–100)')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-dot')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$span,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('score-pill score-pill-a'),
												A2($elm$html$Html$Attributes$style, 'margin-right', '0.4rem')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('A')
											])),
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(aCount))
											])),
										$elm$html$Html$text(' (80–89)')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-dot')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$span,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('score-pill score-pill-b'),
												A2($elm$html$Html$Attributes$style, 'margin-right', '0.4rem')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('B')
											])),
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(bCount))
											])),
										$elm$html$Html$text(' (65–79)')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-dot')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$span,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class('score-pill score-pill-c'),
												A2($elm$html$Html$Attributes$style, 'margin-right', '0.4rem')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('C/D')
											])),
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(cdCount))
											])),
										$elm$html$Html$text(' (<65)')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-dot')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('·')
									])),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('ribbon-item')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$strong,
										_List_Nil,
										_List_fromArray(
											[
												$elm$html$Html$text(
												$elm$core$String$fromInt(
													$elm$core$List$length(filtered)))
											])),
										$elm$html$Html$text(' ranked packages')
									]))
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('dir-toolbar'),
						A2($elm$html$Html$Attributes$style, 'margin-bottom', '1rem'),
						A2($elm$html$Html$Attributes$style, 'display', 'flex'),
						A2($elm$html$Html$Attributes$style, 'justify-content', 'space-between'),
						A2($elm$html$Html$Attributes$style, 'align-items', 'center'),
						A2($elm$html$Html$Attributes$style, 'flex-wrap', 'wrap'),
						A2($elm$html$Html$Attributes$style, 'gap', '0.75rem')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-toolbar-left')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$label,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('check-label')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$input,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$type_('checkbox'),
												$elm$html$Html$Attributes$checked(model.h),
												$elm$html$Html$Events$onClick($author$project$Types$ToggleVerifiedOnly)
											]),
										_List_Nil),
										$elm$html$Html$text(' Proved only')
									])),
								A2(
								$elm$html$Html$label,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('check-label'),
										A2($elm$html$Html$Attributes$style, 'margin-left', '1rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$input,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$type_('checkbox'),
												$elm$html$Html$Attributes$checked(model.aV),
												$elm$html$Html$Events$onClick($author$project$Types$ToggleZeroAxiomsOnly)
											]),
										_List_Nil),
										$elm$html$Html$text(' 0 transitive axioms')
									]))
							])),
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-toolbar-right')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('filter-link'),
										$elm$html$Html$Attributes$href('/seeds'),
										$elm$html$Html$Events$onClick(
										$author$project$Types$NavigateTo($author$project$Types$SeedsList))
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Browse all seeds →')
									]))
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('results-list')
					]),
				$elm$core$List$isEmpty(filtered) ? _List_fromArray(
					[
						A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('state-box')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Loading quality score rankings…')
							]))
					]) : A2(
					$elm$core$List$indexedMap,
					F2(
						function (idx, s) {
							return A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										A2($elm$html$Html$Attributes$style, 'display', 'flex'),
										A2($elm$html$Html$Attributes$style, 'align-items', 'stretch'),
										A2($elm$html$Html$Attributes$style, 'gap', '0.65rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'min-width', '3.1rem'),
												A2($elm$html$Html$Attributes$style, 'display', 'flex'),
												A2($elm$html$Html$Attributes$style, 'align-items', 'center'),
												A2($elm$html$Html$Attributes$style, 'justify-content', 'center'),
												A2($elm$html$Html$Attributes$style, 'font-weight', '700'),
												A2($elm$html$Html$Attributes$style, 'font-size', '0.95rem'),
												A2(
												$elm$html$Html$Attributes$style,
												'color',
												(idx < 3) ? '#b45309' : '#64748b')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(
												'#' + $elm$core$String$fromInt(idx + 1))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'flex', '1'),
												A2($elm$html$Html$Attributes$style, 'min-width', '0')
											]),
										_List_fromArray(
											[
												A2($author$project$Views$fullListRow, model.a2, s)
											]))
									]));
						}),
					A2($elm$core$List$take, 100, filtered)))
			]));
};
var $elm$html$Html$br = _VirtualDom_node('br');
var $author$project$Views$rebuildCard = function (rebuild) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('rebuild-card')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('rebuild-head')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h3,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('rebuild-version')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text(rebuild.b0 + (' (' + (rebuild.bS + ')')))
							])),
						rebuild.db ? A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('rebuild-badge rebuild-match')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('✓ Byte-for-byte Match')
							])) : A2(
						$elm$html$Html$span,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('rebuild-badge rebuild-diff')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Mismatch')
							]))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('rebuild-meta')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						'Commit: ' + A2($elm$core$String$left, 12, rebuild.cE)),
						$elm$html$Html$text(' · '),
						$elm$html$Html$text('Rebuilt by: ' + rebuild.em),
						$elm$html$Html$text(' · '),
						$elm$html$Html$text('Finished: ' + rebuild.dk),
						$elm$html$Html$text(' · '),
						$elm$html$Html$text(
						$elm$core$String$fromInt(rebuild.c9) + ' seconds')
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('rebuild-sha')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						'Expected Rattle SHA-256: ' + $author$project$Views$shortHash(rebuild.dd)),
						A2($elm$html$Html$br, _List_Nil, _List_Nil),
						$elm$html$Html$text(
						'Rebuilt Rattle SHA-256: ' + $author$project$Views$shortHash(rebuild.en))
					])),
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('rebuild-host')
					]),
				_List_fromArray(
					[
						$elm$html$Html$text(
						'Host: ' + (rebuild.dB.cR + (', ' + ($elm$core$String$fromInt(rebuild.dB.fw) + (' vCPUs, ' + ($author$project$Views$trimFloat(rebuild.dB.ed) + ' GB RAM')))))),
						$elm$html$Html$text(' · '),
						$elm$html$Html$text(
						A2($elm$core$String$startsWith, 'rustc ', rebuild.dB.eA) ? rebuild.dB.eA : ('rustc ' + rebuild.dB.eA))
					]))
			]));
};
var $author$project$Views$rebuildsPanel = function (maybeRebuilds) {
	if (maybeRebuilds.$ === 1) {
		return $elm$html$Html$text('');
	} else {
		var rebuilds = maybeRebuilds.a;
		return $elm$core$List$isEmpty(rebuilds.bD) ? A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel rebuilds-panel')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$h2,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('panel-title')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Independent From-Source Bootstrap Rebuilds')
						])),
					A2(
					$elm$html$Html$p,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('rebuilds-note')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Rebuilds scheduled / in progress. Check back soon for independent verification results.')
						]))
				])) : A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel rebuilds-panel')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$h2,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('panel-title')
						]),
					_List_fromArray(
						[
							$elm$html$Html$text('Independent From-Source Bootstrap Rebuilds')
						])),
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('rebuilds-list')
						]),
					A2($elm$core$List$map, $author$project$Views$rebuildCard, rebuilds.bD))
				]));
	}
};
var $author$project$Views$toolchainCard = F3(
	function (copiedCmd, hasExactRebuild, t) {
		var repoUrl = (!$elm$core$String$isEmpty(t.eM)) ? t.eM : ((!$elm$core$String$isEmpty(t.dh)) ? t.dh : 'https://github.com/anthropics/rattle');
		var isWasmProved = t.bS === 'wasm32-proved';
		var isWasm = (t.cr === 'wasm-backend') || A2($elm$core$String$startsWith, 'wasm32-', t.bS);
		var isSource = (t.cr === 'source') && $elm$core$String$isEmpty(t.cj);
		var isPreview = A2($elm$core$String$contains, 'preview', t.b0) || A2($elm$core$String$contains, 'rattle-foundation', t.eM);
		var isMaracaInstallablePreview = isPreview && ((t.bS === 'x86_64-linux') && A2($elm$core$String$endsWith, '.tar.xz', t.dh));
		var isMacArm = t.bS === 'aarch64-darwin';
		var extLabel = A2($elm$core$String$endsWith, '.tar.xz', t.dh) ? '.tar.xz' : (A2($elm$core$String$endsWith, '.tar.gz', t.dh) ? '.tar.gz' : (A2($elm$core$String$endsWith, '.zip', t.dh) ? '.zip' : '.tar.zst'));
		var cmd = isMaracaInstallablePreview ? ('maraca toolchain install ' + t.b0) : ((isPreview && (!$elm$core$String$isEmpty(t.dh))) ? ('curl -fsSLO ' + t.dh) : (isWasm ? ('maraca toolchain install ' + (t.b0 + (' --target ' + t.bS))) : (isMacArm ? ('maraca toolchain install ' + (t.b0 + ' --target aarch64-darwin')) : ('maraca toolchain install ' + t.b0))));
		return A2(
			$elm$html$Html$div,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class('panel tc-card')
				]),
			_List_fromArray(
				[
					A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('tc-head')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('tc-title-group')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$h2,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('tc-title')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('rattle ' + t.b0)
										])),
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class(
											isMacArm ? 'kind-pill kind-root' : 'kind-pill kind-lib')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(t.bS)
										])),
									isPreview ? A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('kind-pill kind-bin')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Community Preview · Rattle Foundation')
										])) : (isWasmProved ? A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('kind-pill kind-root')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('WebAssembly · Proved Backend')
										])) : (isWasm ? A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('kind-pill kind-bin')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('WebAssembly Backend')
										])) : (isMacArm ? A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('kind-pill kind-bin')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Apple Silicon · Prebuilt · Zero Bazel/Homebrew')
										])) : A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('kind-pill kind-lib')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Zero External Deps')
										]))))),
									hasExactRebuild ? A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('rebuild-badge rebuild-match')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('✓ Rebuilt from source (exact SHA-256)')
										])) : $elm$html$Html$text(''),
									(t.bM > 0) ? A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('pkg-ver')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(
											$author$project$Views$formatBytes(t.bM))
										])) : $elm$html$Html$text('')
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('tc-head-right')
								]),
							isSource ? _List_fromArray(
								[
									A2(
									$elm$html$Html$a,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('btn-gold-sm'),
											$elm$html$Html$Attributes$href(repoUrl),
											$elm$html$Html$Attributes$target('_blank')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('jiayaoqijia/rattle-arm ↗')
										]))
								]) : _List_fromArray(
								[
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('muted-cell')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(
											$author$project$Views$formatCount(t.Q) + (' downloads · ' + $author$project$Views$shortTimestamp(t.aM)))
										])),
									A2(
									$elm$html$Html$a,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('btn-gold-sm'),
											$elm$html$Html$Attributes$href(t.c1),
											$elm$html$Html$Attributes$target('_blank')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Download ' + extLabel)
										]))
								]))
						])),
					(!$elm$core$String$isEmpty(t.cT)) ? A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('tc-credit-box')
						]),
					_Utils_ap(
						_List_fromArray(
							[
								A2(
								$elm$html$Html$strong,
								_List_Nil,
								_List_fromArray(
									[
										$elm$html$Html$text('Attribution: ')
									])),
								$elm$html$Html$text(t.cT),
								$elm$html$Html$text(' · '),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href(repoUrl),
										$elm$html$Html$Attributes$target('_blank')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text(repoUrl + ' ↗')
									]))
							]),
						(isPreview && (!$elm$core$String$isEmpty(t.dh))) ? _List_fromArray(
							[
								$elm$html$Html$text(' · '),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href(t.dh),
										$elm$html$Html$Attributes$target('_blank')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Direct release file (' + (extLabel + ') ↗'))
									]))
							]) : _List_Nil)) : $elm$html$Html$text(''),
					A2($author$project$Views$copySnippet, copiedCmd, cmd),
					(!$elm$core$String$isEmpty(t.cx)) ? A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('tc-caveat-box')
						]),
					_List_fromArray(
						[
							A2(
							$elm$html$Html$strong,
							_List_Nil,
							_List_fromArray(
								[
									$elm$html$Html$text('Security & proof scope: ')
								])),
							$elm$html$Html$text(t.cx)
						])) : $elm$html$Html$text(''),
					isSource ? $elm$html$Html$text('') : A2(
					$elm$html$Html$div,
					_List_fromArray(
						[
							$elm$html$Html$Attributes$class('cert-hashes')
						]),
					_List_fromArray(
						[
							$elm$core$String$isEmpty(t.eh) ? $elm$html$Html$text('') : A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('hash-row')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('hash-k')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(
											isMacArm ? 'Arm64 rattle SHA-256' : 'Stage-5 rattle SHA-256')
										])),
									A2(
									$elm$html$Html$code,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('hash-v')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(t.eh)
										]))
								])),
							($elm$core$String$isEmpty(t.ci) || _Utils_eq(t.ci, t.cj)) ? $elm$html$Html$text('') : A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('hash-row')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('hash-k')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(
											isPreview ? 'AnTT archive SHA-256' : 'AnTT prover SHA-256')
										])),
									A2(
									$elm$html$Html$code,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('hash-v')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(t.ci)
										]))
								])),
							A2(
							$elm$html$Html$div,
							_List_fromArray(
								[
									$elm$html$Html$Attributes$class('hash-row')
								]),
							_List_fromArray(
								[
									A2(
									$elm$html$Html$span,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('hash-k')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text('Archive ' + (extLabel + ' SHA-256'))
										])),
									A2(
									$elm$html$Html$code,
									_List_fromArray(
										[
											$elm$html$Html$Attributes$class('hash-v')
										]),
									_List_fromArray(
										[
											$elm$html$Html$text(t.cj)
										]))
								]))
						]))
				]));
	});
var $author$project$Views$toolchainsView = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container dir-page')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('dir-header')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h1,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-title')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Rattle + AnTT Toolchains')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('dir-sub')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Prebuilt Stage-5 Rattle + AnTT for x86-64 Linux and Windows (verified by SHA-256 on install), Apple Silicon macOS (aarch64-darwin) via '),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$href('https://github.com/jiayaoqijia/rattle-arm'),
										$elm$html$Html$Attributes$target('_blank')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('jiayaoqijia/rattle-arm ↗')
									])),
								$elm$html$Html$text(', and community WebAssembly (wasm32) compiler backends.')
							]))
					])),
				$author$project$Views$rebuildsPanel(model.bD),
				function () {
				if ($elm$core$List$isEmpty(model.aU)) {
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('state-box')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Loading toolchains…')
							]));
				} else {
					var targetRank = function (t) {
						return (t.bS === 'x86_64-linux') ? 0 : ((t.bS === 'wasm32-proved') ? 0 : ((t.bS === 'aarch64-darwin') ? 1 : (A2($elm$core$String$contains, 'windows', t.bS) ? 2 : 3)));
					};
					var stripV = function (s) {
						return A2($elm$core$String$startsWith, 'v', s) ? A2($elm$core$String$dropLeft, 1, s) : s;
					};
					var isWasmTc = function (t) {
						return (t.cr === 'wasm-backend') || A2($elm$core$String$startsWith, 'wasm32-', t.bS);
					};
					var hasExactRebuild = function (t) {
						var _v0 = model.bD;
						if (_v0.$ === 1) {
							return false;
						} else {
							var resp = _v0.a;
							return A2(
								$elm$core$List$any,
								function (r) {
									return r.db && (_Utils_eq(
										stripV(r.b0),
										stripV(t.b0)) && _Utils_eq(r.bS, t.bS));
								},
								resp.bD);
						}
					};
					var groupRank = function (t) {
						return ((stripV(t.b0) === '0.1.0') && (!isWasmTc(t))) ? 0 : (A2($elm$core$String$contains, 'preview.4', t.b0) ? 1 : (isWasmTc(t) ? 2 : (A2($elm$core$String$contains, 'alpha', t.b0) ? 3 : (A2($elm$core$String$contains, 'preview.3', t.b0) ? 4 : (A2($elm$core$String$contains, 'preview.2', t.b0) ? 5 : (A2($elm$core$String$contains, 'preview.1', t.b0) ? 6 : 7))))));
					};
					var ordered = A2(
						$elm$core$List$sortBy,
						function (t) {
							return _Utils_Tuple3(
								groupRank(t),
								targetRank(t),
								t.b0);
						},
						model.aU);
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('tc-list')
							]),
						A2(
							$elm$core$List$map,
							function (t) {
								return A3(
									$author$project$Views$toolchainCard,
									model.a2,
									hasExactRebuild(t),
									t);
							},
							ordered));
				}
			}()
			]));
};
var $author$project$Views$transparencyLogView = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('container')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('page-head')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$h1,
						_List_Nil,
						_List_fromArray(
							[
								$elm$html$Html$text('Signed Transparency Log & Supply-Chain Security')
							])),
						A2(
						$elm$html$Html$p,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('page-sub')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Every package publish, yank, and toolchain release on maraca.dev is recorded in an immutable append-only log committed into an RFC 6962 SHA-256 Merkle tree and signed with Ed25519.')
							]))
					])),
				function () {
				var _v0 = model.bX;
				if (_v0.$ === 1) {
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('state-box')
							]),
						_List_fromArray(
							[
								$elm$html$Html$text('Loading signed checkpoint and transparency log entries…')
							]));
				} else {
					var logData = _v0.a;
					var cp = logData.cB;
					return A2(
						$elm$html$Html$div,
						_List_Nil,
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('card'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem'),
										A2($elm$html$Html$Attributes$style, 'padding', '1.25rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'display', 'flex'),
												A2($elm$html$Html$Attributes$style, 'justify-content', 'space-between'),
												A2($elm$html$Html$Attributes$style, 'align-items', 'center'),
												A2($elm$html$Html$Attributes$style, 'flex-wrap', 'wrap'),
												A2($elm$html$Html$Attributes$style, 'gap', '0.75rem'),
												A2($elm$html$Html$Attributes$style, 'margin-bottom', '0.75rem')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$h2,
												_List_fromArray(
													[
														A2($elm$html$Html$Attributes$style, 'margin', '0')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Latest Signed Ed25519 Checkpoint')
													])),
												A2(
												$elm$html$Html$span,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$class('proof-inline proof-ok')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text(
														'✓ ' + ($elm$core$String$fromInt(cp.fj) + (' immutable entries · Key ' + cp.dE)))
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'display', 'grid'),
												A2($elm$html$Html$Attributes$style, 'grid-template-columns', 'repeat(auto-fit, minmax(220px, 1fr))'),
												A2($elm$html$Html$Attributes$style, 'gap', '0.75rem'),
												A2($elm$html$Html$Attributes$style, 'font-size', '0.9rem'),
												A2($elm$html$Html$Attributes$style, 'margin-bottom', '1rem')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																A2($elm$html$Html$Attributes$style, 'color', 'var(--muted)'),
																A2($elm$html$Html$Attributes$style, 'font-size', '0.8rem')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Origin')
															])),
														A2(
														$elm$html$Html$code,
														_List_Nil,
														_List_fromArray(
															[
																$elm$html$Html$text(cp.d_)
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																A2($elm$html$Html$Attributes$style, 'color', 'var(--muted)'),
																A2($elm$html$Html$Attributes$style, 'font-size', '0.8rem')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('RFC 6962 Merkle Root (SHA-256)')
															])),
														A2(
														$elm$html$Html$code,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$title(cp.ez)
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$author$project$Views$shortHash(cp.ez))
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																A2($elm$html$Html$Attributes$style, 'color', 'var(--muted)'),
																A2($elm$html$Html$Attributes$style, 'font-size', '0.8rem')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Ed25519 Public Key')
															])),
														A2(
														$elm$html$Html$code,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$title(cp.eb)
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$author$project$Views$shortHash(cp.eb))
															]))
													])),
												A2(
												$elm$html$Html$div,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																A2($elm$html$Html$Attributes$style, 'color', 'var(--muted)'),
																A2($elm$html$Html$Attributes$style, 'font-size', '0.8rem')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('Ed25519 Signature')
															])),
														A2(
														$elm$html$Html$code,
														_List_fromArray(
															[
																$elm$html$Html$Attributes$title(cp.eI)
															]),
														_List_fromArray(
															[
																$elm$html$Html$text(
																$author$project$Views$shortHash(cp.eI))
															]))
													]))
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'margin-bottom', '0.75rem')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_fromArray(
													[
														A2($elm$html$Html$Attributes$style, 'font-size', '0.85rem'),
														A2($elm$html$Html$Attributes$style, 'color', 'var(--muted)'),
														A2($elm$html$Html$Attributes$style, 'margin-bottom', '0.35rem')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Verify your lockfile\'s Ed25519 checkpoint and RFC 6962 Merkle inclusion proofs locally:')
													])),
												A2($author$project$Views$copySnippet, model.a2, 'maraca verify-log')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'display', 'flex'),
												A2($elm$html$Html$Attributes$style, 'gap', '1rem'),
												A2($elm$html$Html$Attributes$style, 'flex-wrap', 'wrap'),
												A2($elm$html$Html$Attributes$style, 'font-size', '0.85rem')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$href('/api/v1/log/checkpoint'),
														$elm$html$Html$Attributes$target('_blank')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Checkpoint JSON ↗')
													])),
												A2(
												$elm$html$Html$a,
												_List_fromArray(
													[
														$elm$html$Html$Attributes$href('/api/v1/log/entries?limit=50'),
														$elm$html$Html$Attributes$target('_blank')
													]),
												_List_fromArray(
													[
														$elm$html$Html$text('Entries JSON ↗')
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('card'),
										A2($elm$html$Html$Attributes$style, 'margin-bottom', '1.25rem'),
										A2($elm$html$Html$Attributes$style, 'padding', '1.25rem')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'margin-top', '0'),
												A2($elm$html$Html$Attributes$style, 'margin-bottom', '0.5rem')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Secretless GitHub Actions OIDC & Release Cooldowns')
											])),
										A2(
										$elm$html$Html$p,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'margin-top', '0'),
												A2($elm$html$Html$Attributes$style, 'color', 'var(--muted)'),
												A2($elm$html$Html$Attributes$style, 'font-size', '0.92rem')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Publish from GitHub Actions with zero stored secrets using OIDC trusted publishing, and enforce a supply-chain cooldown window ('),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('cooldown_hours = 72')
													])),
												$elm$html$Html$text(') in '),
												A2(
												$elm$html$Html$code,
												_List_Nil,
												_List_fromArray(
													[
														$elm$html$Html$text('maraca.toml')
													])),
												$elm$html$Html$text('.')
											])),
										A2(
										$elm$html$Html$div,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'display', 'grid'),
												A2($elm$html$Html$Attributes$style, 'grid-template-columns', 'repeat(auto-fit, minmax(280px, 1fr))'),
												A2($elm$html$Html$Attributes$style, 'gap', '0.75rem')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$div,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																A2($elm$html$Html$Attributes$style, 'font-size', '0.8rem'),
																A2($elm$html$Html$Attributes$style, 'color', 'var(--muted)'),
																A2($elm$html$Html$Attributes$style, 'margin-bottom', '0.3rem')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('1. Link GitHub repo & generate OIDC workflow')
															])),
														A2($author$project$Views$copySnippet, model.a2, 'maraca init --ci && maraca trust add my_seed --repo owner/repo')
													])),
												A2(
												$elm$html$Html$div,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$div,
														_List_fromArray(
															[
																A2($elm$html$Html$Attributes$style, 'font-size', '0.8rem'),
																A2($elm$html$Html$Attributes$style, 'color', 'var(--muted)'),
																A2($elm$html$Html$Attributes$style, 'margin-bottom', '0.3rem')
															]),
														_List_fromArray(
															[
																$elm$html$Html$text('2. Enforce 72h supply-chain cooldown on add')
															])),
														A2($author$project$Views$copySnippet, model.a2, 'maraca add my_seed --cooldown 72')
													]))
											]))
									])),
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('card'),
										A2($elm$html$Html$Attributes$style, 'padding', '1.25rem'),
										A2($elm$html$Html$Attributes$style, 'overflow-x', 'auto')
									]),
								_List_fromArray(
									[
										A2(
										$elm$html$Html$h2,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'margin-top', '0'),
												A2($elm$html$Html$Attributes$style, 'margin-bottom', '0.75rem')
											]),
										_List_fromArray(
											[
												$elm$html$Html$text(
												'Recent Log Entries (showing ' + ($elm$core$String$fromInt(
													$elm$core$List$length(logData.aG)) + (' of ' + ($elm$core$String$fromInt(logData.e8) + ')'))))
											])),
										A2(
										$elm$html$Html$table,
										_List_fromArray(
											[
												A2($elm$html$Html$Attributes$style, 'width', '100%'),
												A2($elm$html$Html$Attributes$style, 'border-collapse', 'collapse'),
												A2($elm$html$Html$Attributes$style, 'font-size', '0.88rem')
											]),
										_List_fromArray(
											[
												A2(
												$elm$html$Html$thead,
												_List_Nil,
												_List_fromArray(
													[
														A2(
														$elm$html$Html$tr,
														_List_fromArray(
															[
																A2($elm$html$Html$Attributes$style, 'text-align', 'left'),
																A2($elm$html$Html$Attributes$style, 'border-bottom', '1px solid var(--border)')
															]),
														_List_fromArray(
															[
																A2(
																$elm$html$Html$th,
																_List_fromArray(
																	[
																		A2($elm$html$Html$Attributes$style, 'padding', '0.5rem 0.6rem')
																	]),
																_List_fromArray(
																	[
																		$elm$html$Html$text('#')
																	])),
																A2(
																$elm$html$Html$th,
																_List_fromArray(
																	[
																		A2($elm$html$Html$Attributes$style, 'padding', '0.5rem 0.6rem')
																	]),
																_List_fromArray(
																	[
																		$elm$html$Html$text('Event')
																	])),
																A2(
																$elm$html$Html$th,
																_List_fromArray(
																	[
																		A2($elm$html$Html$Attributes$style, 'padding', '0.5rem 0.6rem')
																	]),
																_List_fromArray(
																	[
																		$elm$html$Html$text('Package / Target')
																	])),
																A2(
																$elm$html$Html$th,
																_List_fromArray(
																	[
																		A2($elm$html$Html$Attributes$style, 'padding', '0.5rem 0.6rem')
																	]),
																_List_fromArray(
																	[
																		$elm$html$Html$text('Actor')
																	])),
																A2(
																$elm$html$Html$th,
																_List_fromArray(
																	[
																		A2($elm$html$Html$Attributes$style, 'padding', '0.5rem 0.6rem')
																	]),
																_List_fromArray(
																	[
																		$elm$html$Html$text('Tarball SHA-256')
																	])),
																A2(
																$elm$html$Html$th,
																_List_fromArray(
																	[
																		A2($elm$html$Html$Attributes$style, 'padding', '0.5rem 0.6rem')
																	]),
																_List_fromArray(
																	[
																		$elm$html$Html$text('Timestamp')
																	])),
																A2(
																$elm$html$Html$th,
																_List_fromArray(
																	[
																		A2($elm$html$Html$Attributes$style, 'padding', '0.5rem 0.6rem')
																	]),
																_List_fromArray(
																	[
																		$elm$html$Html$text('Merkle Proof')
																	]))
															]))
													])),
												A2(
												$elm$html$Html$tbody,
												_List_Nil,
												A2(
													$elm$core$List$map,
													function (e) {
														return A2(
															$elm$html$Html$tr,
															_List_fromArray(
																[
																	A2($elm$html$Html$Attributes$style, 'border-bottom', '1px solid var(--border)')
																]),
															_List_fromArray(
																[
																	A2(
																	$elm$html$Html$td,
																	_List_fromArray(
																		[
																			A2($elm$html$Html$Attributes$style, 'padding', '0.45rem 0.6rem')
																		]),
																	_List_fromArray(
																		[
																			A2(
																			$elm$html$Html$code,
																			_List_Nil,
																			_List_fromArray(
																				[
																					$elm$html$Html$text(
																					$elm$core$String$fromInt(e.eE))
																				]))
																		])),
																	A2(
																	$elm$html$Html$td,
																	_List_fromArray(
																		[
																			A2($elm$html$Html$Attributes$style, 'padding', '0.45rem 0.6rem')
																		]),
																	_List_fromArray(
																		[
																			A2(
																			$elm$html$Html$span,
																			_List_fromArray(
																				[
																					$elm$html$Html$Attributes$class(
																					(e.ax === 'publish') ? 'kind-pill kind-lib' : ((e.ax === 'toolchain') ? 'kind-pill kind-root' : 'kind-pill kind-bin'))
																				]),
																			_List_fromArray(
																				[
																					$elm$html$Html$text(e.ax)
																				]))
																		])),
																	A2(
																	$elm$html$Html$td,
																	_List_fromArray(
																		[
																			A2($elm$html$Html$Attributes$style, 'padding', '0.45rem 0.6rem')
																		]),
																	_List_fromArray(
																		[
																			(e.ax === 'publish') ? A2(
																			$elm$html$Html$a,
																			_List_fromArray(
																				[
																					$elm$html$Html$Attributes$href('#/seeds/' + e.eY),
																					$elm$html$Html$Events$onClick(
																					$author$project$Types$NavigateTo(
																						$author$project$Types$SeedDetail(e.eY)))
																				]),
																			_List_fromArray(
																				[
																					$elm$html$Html$text(e.eY + ('@' + e.b0))
																				])) : $elm$html$Html$text(e.eY + ('@' + e.b0))
																		])),
																	A2(
																	$elm$html$Html$td,
																	_List_fromArray(
																		[
																			A2($elm$html$Html$Attributes$style, 'padding', '0.45rem 0.6rem')
																		]),
																	_List_fromArray(
																		[
																			$elm$html$Html$text(e.b9)
																		])),
																	A2(
																	$elm$html$Html$td,
																	_List_fromArray(
																		[
																			A2($elm$html$Html$Attributes$style, 'padding', '0.45rem 0.6rem')
																		]),
																	_List_fromArray(
																		[
																			A2(
																			$elm$html$Html$code,
																			_List_fromArray(
																				[
																					$elm$html$Html$Attributes$title(e.eH)
																				]),
																			_List_fromArray(
																				[
																					$elm$html$Html$text(
																					$elm$core$String$isEmpty(e.eH) ? '—' : $author$project$Views$shortHash(e.eH))
																				]))
																		])),
																	A2(
																	$elm$html$Html$td,
																	_List_fromArray(
																		[
																			A2($elm$html$Html$Attributes$style, 'padding', '0.45rem 0.6rem'),
																			A2($elm$html$Html$Attributes$style, 'white-space', 'nowrap')
																		]),
																	_List_fromArray(
																		[
																			$elm$html$Html$text(
																			$author$project$Views$shortTimestamp(e.fk))
																		])),
																	A2(
																	$elm$html$Html$td,
																	_List_fromArray(
																		[
																			A2($elm$html$Html$Attributes$style, 'padding', '0.45rem 0.6rem')
																		]),
																	_List_fromArray(
																		[
																			A2(
																			$elm$html$Html$a,
																			_List_fromArray(
																				[
																					$elm$html$Html$Attributes$href(
																					'/api/v1/log/entries/' + $elm$core$String$fromInt(e.eE)),
																					$elm$html$Html$Attributes$target('_blank')
																				]),
																			_List_fromArray(
																				[
																					$elm$html$Html$text('Proof ↗')
																				]))
																		]))
																]));
													},
													logData.aG))
											]))
									]))
							]));
				}
			}()
			]));
};
var $author$project$Views$pageView = function (model) {
	var _v0 = model.j;
	switch (_v0.$) {
		case 0:
			return $author$project$Views$homeView(model);
		case 1:
			return A2($author$project$Views$directoryView, 0, model);
		case 2:
			return $author$project$Views$rankingsView(model);
		case 3:
			return $author$project$Views$benchmarksLeaderboardView(model);
		case 4:
			return A2($author$project$Views$directoryView, 1, model);
		case 5:
			return A2($author$project$Views$directoryView, 2, model);
		case 6:
			var _v1 = model.N;
			switch (_v1.$) {
				case 3:
					var d = _v1.a;
					return A2($author$project$Views$detailView, model, d);
				case 1:
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('container')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('state-box')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Loading package metadata and verification certificate…')
									]))
							]));
				case 0:
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('container')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('state-box')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Loading package…')
									]))
							]));
				default:
					return A2(
						$elm$html$Html$div,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('container')
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$div,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('state-box state-err')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Package not found in registry.')
									]))
							]));
			}
		case 7:
			return $author$project$Views$toolchainsView(model);
		case 8:
			return $author$project$Views$transparencyLogView(model);
		case 9:
			return $author$project$Views$docsView(model);
		case 10:
			return $author$project$Views$accountView(model);
		case 11:
			return $author$project$Views$craterView(model);
		case 12:
			return $author$project$Views$goldView(model);
		case 13:
			return $author$project$Views$advisoriesView(model);
		default:
			return $author$project$Views$builderView(model);
	}
};
var $author$project$Types$QueryChanged = function (a) {
	return {$: 13, a: a};
};
var $author$project$Types$SubmitSearch = {$: 14};
var $elm$html$Html$header = _VirtualDom_node('header');
var $elm$html$Html$nav = _VirtualDom_node('nav');
var $author$project$Views$topLink = F3(
	function (current, target, label) {
		return A2(
			$elm$html$Html$a,
			_List_fromArray(
				[
					$elm$html$Html$Attributes$class(
					'topbar-link' + (_Utils_eq(current, target) ? ' topbar-link-active' : '')),
					$elm$html$Html$Attributes$href(
					$author$project$Views$routeToHash(target)),
					$elm$html$Html$Events$onClick(
					$author$project$Types$NavigateTo(target))
				]),
			_List_fromArray(
				[
					$elm$html$Html$text(label)
				]));
	});
var $author$project$Views$topHeader = function (model) {
	return A2(
		$elm$html$Html$header,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('topbar')
			]),
		_List_fromArray(
			[
				A2(
				$elm$html$Html$div,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('topbar-inner')
					]),
				_List_fromArray(
					[
						A2(
						$elm$html$Html$a,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('topbar-brand'),
								$elm$html$Html$Attributes$href('/'),
								$elm$html$Html$Events$onClick(
								$author$project$Types$NavigateTo($author$project$Types$Home))
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('brand-mark')
									]),
								_List_Nil),
								A2(
								$elm$html$Html$span,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('brand-word')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('maraca.dev')
									]))
							])),
						A2(
						$elm$html$Html$form,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('topbar-search'),
								$elm$html$Html$Events$onSubmit($author$project$Types$SubmitSearch)
							]),
						_List_fromArray(
							[
								A2(
								$elm$html$Html$input,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('topbar-search-input'),
										$elm$html$Html$Attributes$type_('search'),
										$elm$html$Html$Attributes$placeholder('Search seeds and AnTT roots (e.g. fin_money, antt_reals)…'),
										$elm$html$Html$Attributes$value(model.e),
										$elm$html$Html$Events$onInput($author$project$Types$QueryChanged)
									]),
								_List_Nil),
								A2(
								$elm$html$Html$button,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('topbar-search-btn'),
										$elm$html$Html$Attributes$type_('submit')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Search')
									]))
							])),
						A2(
						$elm$html$Html$nav,
						_List_fromArray(
							[
								$elm$html$Html$Attributes$class('topbar-nav')
							]),
						_List_fromArray(
							[
								A3($author$project$Views$topLink, model.j, $author$project$Types$SeedsList, 'Seeds'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$Rankings, 'Rankings'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$Benchmarks, 'Benchmarks'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$Programs, 'Programs'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$Roots, 'Roots'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$Crater, 'Crater'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$Gold, 'Gold 50'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$AdvisoriesPage, 'Advisories'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$Toolchains, 'Toolchains'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$TransparencyLog, 'Log'),
								A3($author$project$Views$topLink, model.j, $author$project$Types$QuickStart, 'Docs'),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('topbar-link topbar-gh'),
										$elm$html$Html$Attributes$href('https://discord.gg/ZqFTvpWVJ'),
										$elm$html$Html$Attributes$target('_blank')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('Discord ↗')
									])),
								A2(
								$elm$html$Html$a,
								_List_fromArray(
									[
										$elm$html$Html$Attributes$class('topbar-star'),
										$elm$html$Html$Attributes$href('https://github.com/apenugon/maraca'),
										$elm$html$Html$Attributes$target('_blank'),
										$elm$html$Html$Attributes$rel('noopener'),
										$elm$html$Html$Attributes$title('Star maraca on GitHub')
									]),
								_List_fromArray(
									[
										$elm$html$Html$text('★ Star')
									])),
								function () {
								var _v0 = model.av;
								if (!_v0.$) {
									var user = _v0.a;
									return A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class(
												'topbar-account-btn' + (_Utils_eq(model.j, $author$project$Types$Account) ? ' topbar-account-active' : '')),
												$elm$html$Html$Attributes$href('/tokens'),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo($author$project$Types$Account))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('@' + user.bZ)
											]));
								} else {
									return A2(
										$elm$html$Html$a,
										_List_fromArray(
											[
												$elm$html$Html$Attributes$class(
												'topbar-account-btn' + (_Utils_eq(model.j, $author$project$Types$Account) ? ' topbar-account-active' : '')),
												$elm$html$Html$Attributes$href('/tokens'),
												$elm$html$Html$Events$onClick(
												$author$project$Types$NavigateTo($author$project$Types$Account))
											]),
										_List_fromArray(
											[
												$elm$html$Html$text('Sign In')
											]));
								}
							}()
							]))
					]))
			]));
};
var $author$project$Views$view = function (model) {
	return A2(
		$elm$html$Html$div,
		_List_fromArray(
			[
				$elm$html$Html$Attributes$class('site')
			]),
		_List_fromArray(
			[
				$author$project$Views$topHeader(model),
				$author$project$Views$disclaimerBar,
				A2(
				$elm$html$Html$main_,
				_List_fromArray(
					[
						$elm$html$Html$Attributes$class('site-main')
					]),
				_List_fromArray(
					[
						$author$project$Views$pageView(model)
					])),
				$author$project$Views$footerView(model)
			]));
};
var $author$project$Main$viewDocument = function (model) {
	switch (model.$) {
		case 0:
			return {
				E: _List_fromArray(
					[
						$elm$html$Html$text('Loading maraca.dev...')
					]),
				aT: 'maraca.dev — Rattle Package & Proof Registry'
			};
		case 1:
			return {
				E: _List_fromArray(
					[
						$elm$html$Html$text('Failed to load registry.')
					]),
				aT: 'maraca.dev — Rattle Package & Proof Registry'
			};
		default:
			var data = model.b;
			return {
				E: _List_fromArray(
					[
						$author$project$Views$view(data)
					]),
				aT: function () {
					var _v1 = data.j;
					switch (_v1.$) {
						case 0:
							return 'maraca.dev — The Rattle Package & Proof Registry';
						case 1:
							return 'Seeds — maraca.dev';
						case 2:
							return 'Quality Score Rankings — maraca.dev';
						case 3:
							return 'Speed Benchmarks — maraca.dev';
						case 4:
							return 'Programs — maraca.dev';
						case 5:
							return 'AnTT Roots — maraca.dev';
						case 11:
							return 'Ecosystem Crater Dashboard — maraca.dev';
						case 12:
							return 'Gold Standard Top 50 — maraca.dev';
						case 13:
							return 'Security Advisories — maraca.dev';
						case 6:
							var name = _v1.a;
							return name + ' — maraca.dev';
						case 7:
							return 'Toolchains — maraca.dev';
						case 8:
							return 'Signed Transparency Log — maraca.dev';
						case 9:
							return 'Getting Started — maraca.dev';
						case 10:
							return 'Account & API Tokens — maraca.dev';
						default:
							return 'Stack Builder — maraca.dev';
					}
				}()
			};
	}
};
var $author$project$Main$main = $elm$browser$Browser$application(
	{
		dD: $author$project$Main$init,
		dW: $author$project$Types$UrlChanged,
		dX: $author$project$Types$ClickedLink,
		eZ: function (_v0) {
			return $author$project$Main$copyDone($author$project$Types$CopyDone);
		},
		fs: $author$project$Main$update,
		fC: $author$project$Main$viewDocument
	});
_Platform_export({'Main':{'init':$author$project$Main$main($elm$json$Json$Decode$string)(0)}});}(this));