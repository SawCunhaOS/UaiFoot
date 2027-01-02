namespace UaiFoot.Game
{
    /// <summary>What is said at the table (docs/design/market.md, "Falas da mesa"). {p} is the player.</summary>
    public static class TableLines
    {
        public static readonly string[] Opening =
        {
            "Boa tarde. Pode falar: um telefone está ouvindo, e o outro está anotando.",
            "{p} mandou um abraço. O abraço é grátis. Do resto, a gente conversa.",
            "Sentei, aceitei o café e tirei o relógio. Estou à disposição.",
            "Vim sem pressa. Vim até sem almoço, se isso ajudar a decidir.",
            "Trouxe duas canetas. Uma é para assinar. A outra é para quando eu perder a primeira.",
            "Que cadeira boa. Da última vez, a cadeira era uma bola.",
        };
        public static readonly string[] Thinking =
        {
            "Deixa eu olhar esse papel de longe. De perto eu me emociono.",
            "Um minuto. Vou consultar o outro telefone, que é mais sério.",
            "Hum. Não é um não. Também não é um bom-dia.",
            "Estou fazendo a conta nos dedos. Já fui para a outra mão.",
        };
        public static readonly string[] ClubTakesBargain =
        {
            "Fechado. Mas não conte para ninguém, que eu tenho uma fama a zelar.",
            "Aceitaram! Desliguei rápido, antes que pensassem melhor.",
        };
        public static readonly string[] ClubTakesFair =
        {
            "Preço certo, sem susto. Assim eu chego em casa para o jantar.",
            "Eles toparam. Os dois telefones apertaram as mãos.",
        };
        public static readonly string[] ClubTakesIrresistible =
        {
            "Por esse valor, o clube manda o jogador de banho tomado.",
            "Aceitaram antes de você terminar o número. Até eu levei um susto.",
        };
        public static readonly string[] ClubRefuses =
        {
            "Li a proposta para eles em voz alta. Pediram para eu ler outra coisa.",
            "Recusaram com educação. Foi uma educação bem curta.",
            "Não deu. Um telefone desligou, e o outro foi atrás.",
            "Vou guardar o papel. O verso está limpo e dá uma boa lista de compras.",
        };
        public static readonly string[] ClubRefusesBargain =
        {
            "Com todo o respeito, isso aí é o preço da chuteira. Da esquerda.",
            "Achei que faltava uma folha. Virei, e não faltava.",
        };
        public static readonly string[] PlayerAccepts =
        {
            "{p} disse sim. Disse duas vezes: uma em cada telefone.",
            "Ele topou! Já perguntou o que tem de almoço.",
        };
        public static readonly string[] PlayerAcceptsRaise =
        {
            "Ele não leu até o fim. Leu o número e pediu a caneta.",
        };
        public static readonly string[] PlayerAcceptsPromise =
        {
            "Titular, então. Anotei a promessa nas duas agendas. Ele, na parede de casa.",
        };
        public static readonly string[] PlayerRefuses =
        {
            "{p} agradece a conversa. O casaco ele já tinha vestido.",
            "É não. Foi um não bonito, com obrigado antes e depois.",
            "Insisti nos dois telefones. Ele atendeu os dois e disse não duas vezes.",
            "Hoje não sai negócio. Levo um pão de queijo, para não voltar de mão vazia.",
        };
        public static readonly string[] Signing =
        {
            "Assine aqui, aqui e aqui. Aquele ali é o cardápio, pode pular.",
            "Leia com calma. Eu li, e na página dois tem até vírgula.",
        };
        public static readonly string[] Signed =
        {
            "Foi um prazer. Vou contar para a minha mãe. Ela está no segundo telefone.",
            "Carimbado! Cuide bem dele. E da minha caneta, que ficou com você.",
        };
        public static readonly string[] Left =
        {
            "Tudo bem, eu termino o café. O café não tem culpa.",
            "Vá pensar. Eu também vou, mas de olho fechado.",
        };
        public static readonly string[] DoorClosed =
        {
            "Sobre ele, hoje ninguém atende. Nem eu, que atendo todo mundo.",
            "Ainda é cedo para voltar a esse assunto. Quer falar do tempo?",
        };
        public static readonly string[] Loan =
        {
            "Emprestado, então. Devolva no prazo e com os meiões dobrados.",
        };
        public static readonly string[] LoanDone =
        {
            "Ele vai com uma mala só. Não deixe ele comprar a segunda.",
        };
        public static readonly string[] Free =
        {
            "Este não tem clube. Tem eu, dois telefones e muita vontade de jogar.",
        };
        public static readonly string[] FreeSigned =
        {
            "Ele estava pronto desde cedo. A chuteira veio calçada.",
        };
        public static readonly string[] Accepted =
        {
            "Negócio fechado. O Zé já foi esvaziar o armário, bem devagar.",
        };
        public static readonly string[] Refused =
        {
            "Recusado. Astolfo olhou o valor, olhou você e foi lavar o carro.",
        };
        public static readonly string[] PaidMore =
        {
            "Toparam pagar mais! Astolfo pediu para você vender o carro dele.",
        };
        public static readonly string[] GaveUp =
        {
            "Desistiram. O telefone vermelho ficou mudo e um pouco ofendido.",
        };

        /// <summary>One of them, the same for the same seed.</summary>
        public static string Say(string[] lines, int seed, string player = "") =>
            lines[(seed & int.MaxValue) % lines.Length].Replace("{p}", player);
    }
}
