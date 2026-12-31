//! Diferencias línea a línea entre dos textos (para comparar dos archivos en la vista rápida):
//! la subsecuencia común más larga, con lo igual del principio y del final recortado antes.

/// Una fila de la vista lado a lado: el número de línea de cada lado (`None` = hueco).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub a: Option<usize>,
    pub b: Option<usize>,
}

impl Row {
    pub fn same(&self) -> bool {
        self.a.is_some() && self.b.is_some()
    }
}

/// Como mucho tantas celdas en la tabla (líneas distintas de un lado × del otro); si no, lo del
/// medio se marca entero como distinto.
const MAX_CELLS: usize = 6_000_000;

pub fn diff(a: &[&str], b: &[&str]) -> Vec<Row> {
    let pre = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let suf = a[pre..].iter().rev().zip(b[pre..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (ma, mb) = (&a[pre..a.len() - suf], &b[pre..b.len() - suf]);
    let mut rows: Vec<Row> = (0..pre).map(|i| Row { a: Some(i), b: Some(i) }).collect();
    let (n, m) = (ma.len(), mb.len());
    if n * m <= MAX_CELLS {
        // lcs[i][j] = largo de la común más larga de ma[i..] y mb[j..].
        let w = m + 1;
        let mut lcs = vec![0u32; (n + 1) * w];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                lcs[i * w + j] = if ma[i] == mb[j] { lcs[(i + 1) * w + j + 1] + 1 } else { lcs[(i + 1) * w + j].max(lcs[i * w + j + 1]) };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n || j < m {
            if i < n && j < m && ma[i] == mb[j] {
                rows.push(Row { a: Some(pre + i), b: Some(pre + j) });
                i += 1;
                j += 1;
            } else if j < m && (i == n || lcs[i * w + j + 1] >= lcs[(i + 1) * w + j]) {
                rows.push(Row { a: None, b: Some(pre + j) });
                j += 1;
            } else {
                rows.push(Row { a: Some(pre + i), b: None });
                i += 1;
            }
        }
    } else {
        rows.extend((0..n).map(|i| Row { a: Some(pre + i), b: None }));
        rows.extend((0..m).map(|j| Row { a: None, b: Some(pre + j) }));
    }
    rows.extend((0..suf).map(|k| Row { a: Some(a.len() - suf + k), b: Some(b.len() - suf + k) }));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lineas() {
        let a = ["uno", "dos", "tres", "cuatro"];
        let b = ["uno", "tres", "tres bis", "cuatro"];
        let r = diff(&a, &b);
        let same: Vec<_> = r.iter().filter(|x| x.same()).map(|x| (x.a.unwrap(), x.b.unwrap())).collect();
        assert_eq!(same, vec![(0, 0), (2, 1), (3, 3)]);
        assert!(r.contains(&Row { a: Some(1), b: None }));
        assert!(r.contains(&Row { a: None, b: Some(2) }));
        assert_eq!(diff(&a, &a).iter().filter(|x| x.same()).count(), 4);
        assert_eq!(diff(&[], &b).len(), 4);
    }
}
