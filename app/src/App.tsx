import './App.css'

function App() {

  return (
    <>
      <header>
        <a href="/">Pizzastore</a>
        <a href="/cart">Cart</a>
      </header>
      <main>
        <h1>Products</h1>
        <ul className="products">
          <li>Pizza 1</li>
          <li>Pizza 2</li>
          <li>Pizza 3</li>
        </ul>
      </main>
    </>
  )
}

export default App
