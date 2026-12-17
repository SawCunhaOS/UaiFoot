//! Unico ponto de paralelismo da simulacao (AD-10). Nenhum sistema chama
//! `rayon` direto.

/// Mapeia `items` mantendo a ordem de entrada no resultado, com ou sem a
/// feature `parallel`. Quem chama passa os itens em ordem canonica (de ID, por
/// exemplo); `f` nao pode depender da ordem de execucao.
pub fn par_map_sorted<T, R, F>(items: &[T], f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync + Send,
{
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        items.par_iter().map(f).collect()
    }
    #[cfg(not(feature = "parallel"))]
    {
        items.iter().map(f).collect()
    }
}

/// Roda `f` num pool de `n` threads: os testes de 1 x N threads.
#[cfg(all(test, feature = "parallel"))]
pub(crate) fn com_threads<T: Send>(
    n: usize,
    f: impl FnOnce() -> T + Send,
) -> Result<T, rayon::ThreadPoolBuildError> {
    Ok(rayon::ThreadPoolBuilder::new()
        .num_threads(n)
        .build()?
        .install(f))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_input_order() {
        let items: Vec<u32> = (0..10_000).rev().collect();
        let expected: Vec<u32> = items.iter().map(|x| x * 2).collect();
        assert_eq!(par_map_sorted(&items, |x| x * 2), expected);
    }
}
