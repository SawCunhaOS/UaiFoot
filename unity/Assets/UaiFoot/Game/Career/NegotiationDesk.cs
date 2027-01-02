using System;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The table of E04-02, over the whole screen: price, contract and signature, three chips at a time. Nothing is
    /// spent until "Assinar", and Esc leaves the table.
    /// </summary>
    public static class NegotiationDesk
    {
        public static void Open(App app, VisualElement root, Negotiation deal, Action<bool> closed) =>
            new Desk(app, root, deal, closed);

        private enum Step { Price, Wage, Sign, Over }

        private enum Mood { Thinking, Happy, Angry }

        private sealed class Desk
        {
            private const float Crossing = 0.5f;
            private const int Scale = Art.Pixel;

            private readonly App app;
            private readonly Negotiation deal;
            private readonly VisualElement root, box, dots, choices, speech, costs;
            private readonly ActorStage actors = new ActorStage();
            private readonly ArtStage stage;
            private readonly SeasonStrip[] agent = new SeasonStrip[4];
            private readonly SeasonStrip folder;
            private readonly Action close;
            private VisualElement stamp;
            private Step step;
            private Mood mood = Mood.Thinking;
            private WageOffer wage;
            private bool busy, signed;

            private Career Career => app.Career;
            private string Player => CareerUi.LastName(Career.NameOf(deal.PlayerId));
            private int Seed => deal.PlayerId * 31 + Career.State.Date;

            public Desk(App app, VisualElement root, Negotiation deal, Action<bool> closed)
            {
                this.app = app;
                this.root = root;
                this.deal = deal;
                box = MarketUi.Window(root, "desk", () =>
                {
                    closed?.Invoke(signed);
                    if (signed && !deal.Loan && !deal.Free)
                        SignedScene.Show(app, root, deal.PlayerId);
                }, out close);

                var cover = new CoverStage("market/office", 0.5f, 1f);
                stage = cover.Stage;
                box.Add(cover);
                Vector2Int seat = stage.Point("agent", 300, 214);
                string[] poses = { "idle", "think", "agree", "refuse" };
                for (int i = 0; i < poses.Length; i++)
                    agent[i] = stage.Stand("market/agent-" + poses[i], seat);
                // mine on the left, the player behind the table
                SeasonStrip me = SeasonArt.Picture("portrait/coach-" + CoachFace.Of(Career.State) + "-neutral", Scale);
                if (me != null)
                    stage.Put(me, 112, 128);
                SpriteActor man = actors.Add(stage, Dress(), Scale);
                man.Stand(232 * Scale, 190 * Scale, 2 * Scale);
                SeasonStrip table = SeasonArt.Picture("market/table", Scale);
                if (table != null)
                    stage.Put(table, 104, 170);
                SeasonStrip phone = stage.Stand("market/phone", stage.Point("phone", 396, 196));
                folder = SeasonArt.Picture("market/folder", Scale);
                if (folder != null)
                {
                    stage.Put(folder, 150, 172);
                    folder.style.visibility = Visibility.Hidden;
                }

                dots = Ui.Element("desk-dots");
                costs = Ui.Element("desk-costs");
                box.Add(Ui.Element("desk-top", dots, Ui.Element("grow"), costs));
                speech = Ui.Element("desk-speech");
                box.Add(speech);
                choices = Ui.Element("desk-choices");
                box.Add(choices);

                float time = 0f;
                box.schedule.Execute(() =>
                {
                    time += 0.1f;
                    bool still = app.Still;
                    actors.Tick(time, still);
                    foreach (SeasonStrip strip in agent)
                        strip?.Loop(still ? 0f : time);
                    phone?.Loop(still ? 0f : time);
                }).Every(100);
                box.RegisterCallback<DetachFromPanelEvent>(_ => actors.Dispose());

                // a loan has its terms fixed; a free agent has no club to pay
                step = deal.Loan ? Step.Sign : deal.Free ? Step.Wage : Step.Price;
                string[] opening = deal.Loan ? TableLines.Loan : deal.Free ? TableLines.Free : TableLines.Opening;
                Say(Mood.Thinking, TableLines.Say(opening, Seed, Player), null);
                Build();
            }

            private KitColors Dress()
            {
                int look = Career.LookOf(deal.PlayerId);
                Club club = app.Data.GetClub(deal.FromClub >= 0 ? deal.FromClub : Career.State.ClubId);
                return ActorStage.Colors(club.Kits[0], look);
            }

            private void Say(Mood next, string line, string reason)
            {
                mood = next;
                int pose = busy ? 1 : next == Mood.Happy ? 2 : next == Mood.Angry ? 3 : 0;
                for (int i = 0; i < agent.Length; i++)
                {
                    if (agent[i] != null)
                        agent[i].style.visibility = i == pose ? Visibility.Visible : Visibility.Hidden;
                }
                speech.Clear();
                int rep = 1 + Math.Max(0, deal.FromClub) % 3;
                string face = next == Mood.Happy ? "happy" : next == Mood.Angry ? "angry" : "neutral";
                speech.Add(ApproachUi.Piece("market/rep-" + rep + "-" + face, 2));
                var words = Ui.Element("bubble desk-bubble", Ui.Text(line, "semi t24 desk-words"));
                if (!string.IsNullOrEmpty(reason))
                    words.Add(Ui.Text(reason, "bold t24 desk-words"));
                speech.Add(words);
            }

            private void Build()
            {
                dots.Clear();
                string[] names = { "Preço", "Contrato", "Assinar" };
                for (int i = 0; i < names.Length; i++)
                    dots.Add(Ui.Text(names[i], i == (int)step ? "badge bold dot-on" : "badge bold"));

                costs.Clear();
                MarketCost cost = deal.Cost;
                costs.Add(Ui.Text("Caixa hoje " + MarketUi.Money(Career.Cash), "badge bold"));
                if (step == Step.Sign)
                {
                    costs.Add(Ui.Text("Depois " + MarketUi.Money(cost.CashAfter), "badge bold"));
                    costs.Add(Ui.Text("Folha depois " + MarketUi.Money(cost.WageBillAfter), "badge bold"));
                }
                else
                {
                    costs.Add(Ui.Text("Folha hoje " + MarketUi.Money(Career.WageBill(Career.State.ClubId)), "badge bold"));
                }

                choices.Clear();
                var chips = Ui.Element("desk-chips");
                var foot = Ui.Element("row");
                choices.Add(chips);
                choices.Add(foot);
                Button first = null;
                if (step == Step.Price)
                {
                    (PriceOffer Offer, string Name)[] offers =
                    {
                        (PriceOffer.Bargain, "Pechincha"), (PriceOffer.Fair, "Justo"),
                        (PriceOffer.Irresistible, "Irrecusável"),
                    };
                    foreach ((PriceOffer offer, string name) in offers)
                    {
                        Button chip = Chip("price-" + offer.ToString().ToLowerInvariant(), name,
                            () => Price(offer),
                            Ui.Text(MarketUi.Money(deal.PriceOf(offer)), "bold t36 chip-line"),
                            Ui.Text(deal.PricePercent(offer) + "% de chance", "semi t24 chip-line"));
                        chips.Add(chip);
                        if (offer == PriceOffer.Fair)
                            first = chip;
                    }
                }
                else if (step == Step.Wage)
                {
                    (WageOffer Offer, string Name)[] offers =
                    {
                        (WageOffer.Fair, "Salário justo, 2 anos"), (WageOffer.Raise, "+25%, 3 anos"),
                        (WageOffer.Promise, "-15% e vaga de titular"),
                    };
                    foreach ((WageOffer offer, string name) in offers)
                    {
                        Button chip = Chip("wage-" + offer.ToString().ToLowerInvariant(), name, () => Wage(offer),
                            Reasons(deal.PreviewAnswer(offer)));
                        chips.Add(chip);
                        if (offer == WageOffer.Fair)
                            first = chip;
                    }
                }
                else if (step == Step.Sign)
                {
                    var paper = Ui.Element("panel desk-paper",
                        Ui.Text(deal.Loan ? "Empréstimo até o fim do ano" : Career.NameOf(deal.PlayerId), "j t36"),
                        Ui.Text((deal.Free ? "Sem preço" : (deal.Loan ? "Taxa " : "Preço ") + MarketUi.Money(deal.Price))
                            + " · salário " + MarketUi.Money(deal.Wage) + " por rodada"
                            + (deal.Years > 0 ? " · " + deal.Years + (deal.Years == 1 ? " ano" : " anos") : ""), "semi t24"));
                    PlayerState state = System.Array.Find(Career.State.Players, p => p.Id == deal.PlayerId);
                    if (state != null && (state.InjuredUntil > Career.State.Date || state.Suspended > 0))
                        paper.Add(Ui.Text(state.Suspended > 0 ? "Vem suspenso" : "Vem machucado", "badge bold arrow-down"));
                    chips.Add(paper);
                    first = CareerUi.Button(app, "Assinar", Sign, "btn-primary t36", "desk-sign");
                    foot.Add(first);
                }

                Button leave = CareerUi.Button(app, step == Step.Over ? "Voltar ao mercado" : "Levantar da mesa",
                    close, null, "desk-leave");
                foot.Add(leave);
                Button focus = first ?? leave;
                focus.schedule.Execute(() => focus.Focus());
            }

            private Button Chip(string name, string title, Action pick, params VisualElement[] lines)
            {
                Button chip = CareerUi.Holder(app, () =>
                {
                    if (!busy)
                        pick();
                }, "btn desk-chip", Ui.Text(title, "j t36 chip-line"));
                chip.name = name;
                foreach (VisualElement line in lines)
                {
                    line.pickingMode = PickingMode.Ignore;
                    chip.Add(line);
                }
                return chip;
            }

            // what weighs for and against, with its sign
            private static VisualElement[] Reasons(PlayerAnswer answer)
            {
                var lines = new System.Collections.Generic.List<VisualElement>();
                foreach ((string reason, int points) in answer.Reasons)
                {
                    if (points != 0 && lines.Count < 3)
                        lines.Add(Ui.Text((points > 0 ? "+ " : "- ") + reason.TrimEnd('.'), "chip-reason"));
                }
                return lines.ToArray();
            }

            private void Price(PriceOffer offer)
            {
                Propose(() => deal.ProposePrice(offer), result =>
                {
                    if (result.Ok)
                    {
                        string[] lines = offer == PriceOffer.Bargain ? TableLines.ClubTakesBargain
                            : offer == PriceOffer.Fair ? TableLines.ClubTakesFair : TableLines.ClubTakesIrresistible;
                        step = Step.Wage;
                        Say(Mood.Happy, TableLines.Say(lines, Seed, Player), null);
                    }
                    else if (MarketUi.DoorClosed(Career, deal.PlayerId))
                    {
                        Refused(offer == PriceOffer.Bargain ? TableLines.ClubRefusesBargain : TableLines.ClubRefuses,
                            result.Message);
                    }
                    else
                    {
                        NotSaid(result.Message);
                    }
                });
            }

            private void Wage(WageOffer offer)
            {
                wage = offer;
                Propose(() => deal.ProposeWage(offer), result =>
                {
                    if (result.Ok)
                    {
                        string[] lines = wage == WageOffer.Raise ? TableLines.PlayerAcceptsRaise
                            : wage == WageOffer.Promise ? TableLines.PlayerAcceptsPromise : TableLines.PlayerAccepts;
                        step = Step.Sign;
                        Say(Mood.Happy, TableLines.Say(lines, Seed, Player), TableLines.Say(TableLines.Signing, Seed));
                    }
                    else if (MarketUi.DoorClosed(Career, deal.PlayerId))
                    {
                        Refused(TableLines.PlayerRefuses, result.Message);
                    }
                    else
                    {
                        NotSaid(result.Message);
                    }
                });
            }

            // no money or no room in the wage bill: nothing was said to them, so the talk goes on
            private void NotSaid(string reason)
            {
                Say(Mood.Thinking, reason, null);
                app.Play("erro");
            }

            private void Refused(string[] lines, string reason)
            {
                step = Step.Over;
                Say(Mood.Angry, TableLines.Say(lines, Seed, Player), reason);
                Stamp("market/stamp-refused");
                app.Play("erro");
            }

            // the folder crosses the table and then the answer is read
            private void Propose(Func<MarketResult> ask, Action<MarketResult> answer)
            {
                busy = true;
                choices.SetEnabled(false);
                MarketResult result = ask();
                // a refusal has closed a door: it must survive a crash
                app.SaveCareer();
                Say(Mood.Thinking, TableLines.Say(TableLines.Thinking, Seed + (int)step), null);
                void Reveal()
                {
                    busy = false;
                    choices.SetEnabled(true);
                    if (folder != null)
                        folder.style.visibility = Visibility.Hidden;
                    answer(result);
                    Build();
                }
                if (app.Still || folder == null)
                {
                    Reveal();
                    return;
                }
                folder.style.visibility = Visibility.Visible;
                app.Motion.Tween(Crossing, t =>
                {
                    folder.Play(t);
                    folder.style.left = Motion.Snap(Mathf.Lerp(150f, 282f, t) * Scale);
                }, 0f, Reveal);
            }

            private void Sign()
            {
                MarketResult result = deal.Sign();
                if (!result.Ok)
                {
                    Say(Mood.Angry, result.Message, null);
                    app.Play("erro");
                    Build();
                    return;
                }
                signed = true;
                app.SaveCareer();
                if (!deal.Loan && !deal.Free)
                {
                    close();
                    return;
                }
                step = Step.Over;
                Say(Mood.Happy, TableLines.Say(deal.Loan ? TableLines.LoanDone : TableLines.FreeSigned, Seed, Player),
                    result.Message);
                Stamp("market/stamp-closed");
                Build();
            }

            private void Stamp(string name)
            {
                stamp?.RemoveFromHierarchy();
                SeasonStrip mark = SeasonArt.Picture(name, 2 * Scale);
                if (mark == null)
                    return;
                stamp = stage.Put(mark, 208, 140);
                if (!app.Still)
                    Fx.Pop(app.Motion, stamp);
            }
        }
    }
}
