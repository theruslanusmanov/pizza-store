import './App.css'
import {Link, Route, Routes} from "react-router";
import {Main} from "./components/main/Main.tsx";
import {Cart} from "./components/cart/Cart.tsx";
import {Login} from "./components/login/Login.tsx";

function App() {

    return (
        <>
            <header>
                <div className="header__block">
                    <Link to="/" className="logo">Pizzastore</Link>
                    <div className="location__button">
                        <div className="location">
                            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
                                <path fill-rule="evenodd"
                                      d="M16.277 19.69C18.76 17.266 21.6 14.497 21.6 9.6 21.6 4.298 17.4 0 12 0S2.4 4.298 2.4 9.6c0 4.898 2.84 7.667 5.324 10.09 1.208 1.177 2.332 2.273 3.004 3.492.261.472.733.818 1.272.818.54 0 1.012-.346 1.273-.818.672-1.22 1.796-2.315 3.004-3.493M12 13.2A3.6 3.6 0 1 0 12 6a3.6 3.6 0 0 0 0 7.2"
                                      clip-rule="evenodd"></path>
                            </svg>
                        </div>
                        <span>Choose your location</span>
                    </div>
                </div>
                <div className="header__block">
                    <Link to="/cart" className="cart__button">
                        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" aria-hidden="true">
                            <path
                                d="M10.189 5.467c.63-.646 1.362-1.868 1.834-4.17A.247.247 0 0 0 11.78 1h-3.9a.25.25 0 0 0-.249.225l-.38 3.792c-.078.793.576 1.21 1.274 1.236h.003c.641.025 1.225-.34 1.66-.786"></path>
                            <path
                                d="M6.119 1.275A.25.25 0 0 0 5.869 1h-.75a1.25 1.25 0 0 0-1.242 1.112L2.37 15.669A3 3 0 0 0 5.352 19H15a3 3 0 0 0 3-3V2.25C18 1.56 17.44 1 16.75 1h-2.934a.25.25 0 0 0-.248.208c-.502 2.727-1.372 4.35-2.306 5.307-.731.749-1.721 1.279-2.786 1.238H8.47c-1.557-.06-2.876-1.237-2.71-2.885z"></path>
                        </svg>
                        Cart
                    </Link>
                    <Link to="/login" className="login__button">
                        Login
                    </Link>
                </div>
            </header>
            <main>
                <Routes>
                    <Route path="/" element={<Main/>}/>
                    <Route path="/cart" element={<Cart/>}/>
                    <Route path="/login" element={<Login/>}/>
                </Routes>
            </main>
        </>
    )
}

export default App
