// ── вычисление ──────────────────────────────────────────────────────────────
// разбор сверху вниз: сумма → произведение → знак → степень (справа налево) → %, ² → число,
// скобки, π, √. Число вплотную к скобке, π или √ — умножение: 2π, 3(1+2), 2√9

struct P<'a> {
    s: &'a [char],
    i: usize,
}

impl P<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        let ok = self.peek() == Some(c);
        self.i += ok as usize;
        ok
    }

    fn sum(&mut self) -> Result<f64, ()> {
        let mut v = self.product()?;
        loop {
            if self.eat('+') {
                v += self.product()?;
            } else if self.eat('−') || self.eat('-') {
                v -= self.product()?;
            } else {
                return Ok(v);
            }
        }
    }

    fn product(&mut self) -> Result<f64, ()> {
        let mut v = self.unary()?;
        loop {
            if self.eat('×') || self.eat('*') {
                v *= self.unary()?;
            } else if self.eat('÷') || self.eat('/') {
                v /= self.unary()?;
            } else if matches!(self.peek(), Some('(' | 'π' | '√')) || self.peek().is_some_and(|c| c.is_ascii_digit()) {
                v *= self.power()?;
            } else {
                return Ok(v);
            }
        }
    }

    fn unary(&mut self) -> Result<f64, ()> {
        if self.eat('−') || self.eat('-') {
            return Ok(-self.unary()?);
        }
        if self.eat('+') {
            return self.unary();
        }
        self.power()
    }

    fn power(&mut self) -> Result<f64, ()> {
        let b = self.postfix()?;
        if self.eat('^') {
            // 2^-1, 2^3^2 = 2^9
            return Ok(b.powf(self.unary()?));
        }
        Ok(b)
    }

    fn postfix(&mut self) -> Result<f64, ()> {
        let mut v = self.atom()?;
        loop {
            if self.eat('%') {
                v /= 100.0;
            } else if self.eat('²') {
                v *= v;
            } else {
                return Ok(v);
            }
        }
    }

    fn atom(&mut self) -> Result<f64, ()> {
        if self.eat('(') {
            let v = self.sum()?;
            // незакрытая скобка в конце — как закрытая: «2×(3+4» уже считается
            if !self.eat(')') && self.peek().is_some() {
                return Err(());
            }
            return Ok(v);
        }
        if self.eat('π') {
            return Ok(std::f64::consts::PI);
        }
        if self.eat('√') {
            return Ok(self.postfix()?.sqrt());
        }
        let start = self.i;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_digit() || c == '.' || c == ',')
        {
            self.i += 1;
        }
        // порядок из ответа: 1e20, 1e−7
        if self.i > start && self.eat('e') {
            let _ = self.eat('−') || self.eat('-') || self.eat('+');
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.i += 1;
            }
        }
        let num: String = self.s[start..self.i]
            .iter()
            .map(|&c| match c {
                ',' => '.',
                '−' => '-',
                c => c,
            })
            .collect();
        num.parse().map_err(|_| ())
    }
}

pub fn eval(expr: &str) -> Result<f64, ()> {
    let s: Vec<char> = expr.chars().filter(|c| !c.is_whitespace()).collect();
    if s.is_empty() {
        return Err(());
    }
    let mut p = P { s: &s, i: 0 };
    let v = p.sum()?;
    if p.i < s.len() || !v.is_finite() {
        return Err(());
    }
    Ok(v)
}

/// ответ: целое — без точки, иначе до 10 значащих цифр; очень большое и малое — с порядком
pub fn fmt(v: f64) -> String {
    let v = if v == 0.0 { 0.0 } else { v };
    let neg = v < 0.0;
    let a = v.abs();
    if a != 0.0 && !(1e-6..1e15).contains(&a) {
        let s = format!("{:.9e}", a);
        // Безопасный split: ищем 'e' в строке
        let (m, e) = if let Some(idx) = s.find('e') {
            s.split_at(idx)
        } else {
            (&s, "0")
        };
        let m = m.trim_end_matches('0').trim_end_matches('.');
        let s = format!("{m}e{e}");
        let s = if neg { format!("−{}", s.trim_start_matches('−')) } else { s };
        return s;
    }
    let digits = (9 - a.log10().floor().max(0.0) as i32).max(0) as usize;
    let s = format!("{:.*}", digits, v);
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    };
    let s = if neg { format!("−{}", s.trim_start_matches('−')) } else { s };
    s
}