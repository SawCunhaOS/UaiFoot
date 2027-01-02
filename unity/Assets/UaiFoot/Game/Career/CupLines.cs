namespace UaiFoot.Game
{
    /// <summary>What is said at the draw and under the cup (docs/design/newspaper.md, "Copas e estadual"). {opp} is the other club.</summary>
    public static class CupLines
    {
        public static readonly string[] Open =
        {
            "O moço mexe as bolinhas como quem escolhe tomate na feira.",
            "Vou fechar os olhos, chefe. Depois você me conta.",
            "O Astolfo está de dedos cruzados. Até o da chave da garagem.",
            "Essa bolinha ficou por último na tigela. Conheço gente assim.",
        };
        public static readonly string[] Final =
        {
            "Duas bolinhas só, chefe. E nenhuma delas me deixou dormir.",
            "Final contra {opp}. Passei a camisa boa e queimei a outra.",
            "{opp}, na final. A bolinha tremeu. Ou foi a minha mão.",
        };
        public static readonly string[] Derby =
        {
            "{opp}! Tanta bolinha, e sai o vizinho. Conto ao Juca depois.",
            "É {opp}. O pano do Juca nem secou do último.",
            "Deu {opp}. Esta semana eu compro pão em outro bairro.",
        };
        public static readonly string[] Giant =
        {
            "{opp}. Jogam lá em cima. Sorte que o elenco gosta de escada.",
            "Saiu {opp}. O Astolfo mandou conferir a bolinha. Duas vezes.",
            "É {opp}. Respira, chefe. Eu respiro depois.",
        };
        public static readonly string[] Lower =
        {
            "{opp}. Jogam lá embaixo, sem medo. Medo tenho eu.",
            "Saiu {opp}. Não sorria, chefe, que a tigela está olhando.",
            "É {opp}. O elenco gostou demais. Vou esconder a tabela deles.",
        };
        public static readonly string[] Home =
        {
            "{opp}, e é aqui. Dona Cida já perguntou quantos pratos.",
            "Em casa, contra {opp}. O Ventania nem precisa fazer mala.",
            "{opp} vem aqui. Vou varrer o vestiário deles. Por cima.",
        };
        public static readonly string[] Away =
        {
            "{opp}, e é lá. O motorista sabe o caminho. Vou levar um mapa.",
            "Fora, contra {opp}. Separei a garrafa térmica grande.",
            "{opp}, e é fora. Levo travesseiro ou coragem? Levo os dois.",
        };
        // who says it (the portrait code) and what
        public static readonly (string Code, string Words)[] NationalParty =
        {
            ("presi", "Ela vai dormir na minha vaga. O Ventania que pare do lado."),
            ("cida", "Bonita. Agora tira da mesa, que eu vou servir."),
            ("juca", "Eu disse que dava! Está no pano, embaixo de outras cinco faixas!"),
            ("bia", "Eu estou na última fila, e ela brilha até aqui."),
            ("ze", "Engraxei a taça também, chefe. Estava com cara de quem andou muito."),
        };
        public static readonly (string Code, string Words)[] StateParty =
        {
            ("prefeito", "Declaro inaugurada a jarra! Segurem pela alça. O bico é do suco."),
            ("cida", "Já enchi. Quem erguer, ergue devagar."),
            ("presi", "É uma jarra. Mas é a minha jarra. Do clube, eu quis dizer."),
            ("juca", "Meu cunhado vem almoçar. Vai beber dela, e vai ser calado!"),
            ("tiao", "Ela pinga um pouquinho, chefe. Sorri para a foto e não olha o sapato."),
        };
    }
}
